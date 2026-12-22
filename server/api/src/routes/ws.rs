//! WebSocket ticket issuance and the `/v1/ws` gateway.

use std::collections::HashSet;
use std::time::Duration;

use axum::{
    Json,
    extract::{
        FromRequestParts, Query, Request, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderValue, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use tokio::sync::broadcast::error::RecvError;
use tokio::time::{Instant as TokioInstant, MissedTickBehavior, interval_at, sleep_until};
use uuid::Uuid;
use vimto_common::{
    DmTypingStartPayload, PROTOCOL_VERSION, PresenceStatus, ReadyCommunity, ReadyPayload,
    ServerEvent, TypingStartPayload, WsEnvelope, WsTicketResponse,
};
use vimto_communities::ChannelKind as DomainChannelKind;

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::extract::{AuthUser, map_auth_error};
use crate::realtime::{
    publish_dm_typing_started, publish_presence_to_co_members, publish_typing_started,
};
use crate::routes::auth::consume_rate_limit;
use crate::routes::communities::{map_error as map_communities_error, to_channel, to_community};
use crate::routes::messages::{map_error as map_messaging_error, to_channel_read};
use crate::routes::users::to_public_user;

/// Query parameters for `GET /v1/ws`.
#[derive(Debug, Deserialize)]
pub struct WsQuery {
    /// Single-use ticket issued by `POST /v1/auth/ws-ticket`.
    pub ticket: Option<String>,
}

/// Validate the `Origin` header against the configured CORS allowlist.
///
/// - No `Origin` header → allowed (native clients and tests).
/// - Present `Origin` must match an allowlisted origin (ASCII
///   case-insensitive on the full origin string).
/// - Non-UTF-8 or unknown origins are rejected.
pub fn origin_allowed(allowed: &[HeaderValue], origin: Option<&HeaderValue>) -> bool {
    let Some(origin) = origin else {
        return true;
    };
    let Ok(origin) = origin.to_str() else {
        return false;
    };
    allowed.iter().any(|candidate| {
        candidate
            .to_str()
            .is_ok_and(|allowed_origin| allowed_origin.eq_ignore_ascii_case(origin))
    })
}

/// `POST /v1/auth/ws-ticket` — mint a single-use WebSocket ticket (Bearer
/// auth; rate-limited `ws_ticket:user` = 30 per 5 minutes per user).
pub async fn ws_ticket(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<WsTicketResponse>> {
    let key = format!("ws_ticket:user:{}", auth.id);
    consume_rate_limit(&state, &key, state.rate_limits.ws_ticket_per_user)?;
    let (ticket, expires_in) = state.tickets.issue(auth.id).await;
    Ok(Json(WsTicketResponse { ticket, expires_in }))
}

/// `GET /v1/ws?ticket=<ticket>` — validate origin + single-use ticket, then
/// upgrade to a WebSocket.
///
/// Ticket and origin checks run before extracting `WebSocketUpgrade`, so
/// missing/invalid/expired/reused tickets and disallowed origins always yield
/// a proper JSON `401 UNAUTHORIZED` envelope without upgrading.
pub async fn ws_handler(State(state): State<AppState>, request: Request) -> AppResult<Response> {
    let (mut parts, _body) = request.into_parts();

    let query = Query::<WsQuery>::try_from_uri(&parts.uri)
        .map_err(|_| AppError::Unauthorized("Missing ticket".to_owned()))?;
    let ticket = query
        .0
        .ticket
        .as_deref()
        .map(str::trim)
        .filter(|ticket| !ticket.is_empty())
        .ok_or_else(|| AppError::Unauthorized("Missing ticket".to_owned()))?
        .to_owned();

    if !origin_allowed(&state.allowed_origins, parts.headers.get(header::ORIGIN)) {
        return Err(AppError::Unauthorized("Origin is not allowed".to_owned()));
    }

    let Some(user_id) = state.tickets.consume(&ticket).await else {
        return Err(AppError::Unauthorized(
            "Invalid or expired ticket".to_owned(),
        ));
    };

    let websocket = match WebSocketUpgrade::from_request_parts(&mut parts, &state).await {
        Ok(websocket) => websocket,
        Err(rejection) => return Ok(rejection.into_response()),
    };

    Ok(websocket
        .on_upgrade(move |socket| handle_socket(state, user_id, socket))
        .into_response())
}

/// Build the `ready` snapshot for a newly connected user.
async fn build_ready_payload(
    state: &AppState,
    user_id: Uuid,
    co_member_ids: &[Uuid],
) -> Result<ReadyPayload, AppError> {
    let profile = state.auth.get_user(user_id).await.map_err(map_auth_error)?;

    let communities = state
        .communities
        .list_communities(user_id)
        .await
        .map_err(map_communities_error)?;

    let mut ready_communities = Vec::with_capacity(communities.len());
    let mut voice_channel_ids = Vec::new();
    for community in communities {
        let channels = state
            .communities
            .list_channels(user_id, community.id)
            .await
            .map_err(map_communities_error)?;
        for channel in &channels {
            if channel.kind == DomainChannelKind::Voice {
                voice_channel_ids.push(channel.id);
            }
        }
        ready_communities.push(ReadyCommunity {
            community: to_community(community),
            channels: channels.into_iter().map(to_channel).collect(),
        });
    }

    let co_members: HashSet<Uuid> = co_member_ids.iter().copied().collect();
    let mut online_user_ids: Vec<Uuid> = state
        .presence
        .online_user_ids()
        .into_iter()
        .filter(|online_id| co_members.contains(online_id))
        .collect();
    // The caller is always included, even with no shared communities.
    online_user_ids.push(user_id);
    online_user_ids.sort_unstable();
    online_user_ids.dedup();

    let read_state = state
        .messaging
        .channel_reads_for_user(user_id)
        .await
        .map_err(map_messaging_error)?
        .into_iter()
        .map(to_channel_read)
        .collect();

    let voice_states = state.voice_state.snapshot_for(&voice_channel_ids);

    Ok(ReadyPayload {
        user: to_public_user(profile),
        communities: ready_communities,
        online_user_ids,
        read_state,
        voice_states,
    })
}

/// Tolerantly handle an inbound text frame: malformed JSON, unsupported
/// protocol versions, and unknown command types are logged at debug level and
/// ignored without closing the connection. `typing.start` is validated and
/// coalesced; invalid typing commands are silently ignored as well.
async fn handle_client_text(state: &AppState, user_id: Uuid, text: &str) {
    let envelope = match serde_json::from_str::<WsEnvelope>(text) {
        Ok(envelope) => envelope,
        Err(error) => {
            tracing::debug!(%user_id, %error, "ignoring malformed WS client frame");
            return;
        }
    };
    if envelope.v != PROTOCOL_VERSION {
        tracing::debug!(
            %user_id,
            version = envelope.v,
            "ignoring WS frame with unsupported protocol version"
        );
        return;
    }
    match envelope.kind.as_str() {
        "typing.start" => {
            let payload = match serde_json::from_value::<TypingStartPayload>(envelope.payload) {
                Ok(payload) => payload,
                Err(error) => {
                    tracing::debug!(%user_id, %error, "ignoring typing.start with invalid payload");
                    return;
                }
            };
            handle_typing_start(state, user_id, payload.channel_id).await;
        }
        "dm.typing.start" => {
            let payload = match serde_json::from_value::<DmTypingStartPayload>(envelope.payload) {
                Ok(payload) => payload,
                Err(error) => {
                    tracing::debug!(%user_id, %error, "ignoring dm.typing.start with invalid payload");
                    return;
                }
            };
            handle_dm_typing_start(state, user_id, payload.conversation_id).await;
        }
        _ => {
            tracing::debug!(
                %user_id,
                kind = %envelope.kind,
                "ignoring unknown WS client command"
            );
        }
    }
}

/// Validate a `dm.typing.start` command (participant + still accepted friends
/// with no block) and broadcast `dm.typing.started` to the other participant,
/// coalesced per `(user, conversation)`.
async fn handle_dm_typing_start(state: &AppState, user_id: Uuid, conversation_id: Uuid) {
    let peer_id = match state
        .direct
        .participant_peer(conversation_id, user_id)
        .await
    {
        Ok(Some(peer_id)) => peer_id,
        Ok(None) => {
            tracing::debug!(%user_id, %conversation_id, "ignoring dm.typing.start for unknown conversation");
            return;
        }
        Err(error) => {
            tracing::warn!(%error, %user_id, "failed to check DM participation for dm.typing.start");
            return;
        }
    };
    let are_friends = match state.social.are_friends(user_id, peer_id).await {
        Ok(are_friends) => are_friends,
        Err(error) => {
            tracing::warn!(%error, %user_id, "failed to check friendship for dm.typing.start");
            return;
        }
    };
    let blocked = match state.social.is_blocked_between(user_id, peer_id).await {
        Ok(blocked) => blocked,
        Err(error) => {
            tracing::warn!(%error, %user_id, "failed to check block for dm.typing.start");
            return;
        }
    };
    if !are_friends || blocked {
        tracing::debug!(%user_id, %conversation_id, "ignoring dm.typing.start from non-friend/blocked user");
        return;
    }
    if state.typing.allow(user_id, conversation_id) {
        publish_dm_typing_started(state, peer_id, conversation_id, user_id);
    }
}

/// Validate a `typing.start` command (member of a text channel's community)
/// and broadcast `typing.started` if the per-`(user, channel)` coalescing
/// window allows it.
async fn handle_typing_start(state: &AppState, user_id: Uuid, channel_id: Uuid) {
    let channel = match state.communities.get_channel(channel_id).await {
        Ok(Some(channel)) => channel,
        Ok(None) => {
            tracing::debug!(%user_id, %channel_id, "ignoring typing.start for unknown channel");
            return;
        }
        Err(error) => {
            tracing::warn!(%error, %user_id, "failed to load channel for typing.start");
            return;
        }
    };
    match state
        .communities
        .member_role(channel.community_id, user_id)
        .await
    {
        Ok(Some(_role)) => {}
        Ok(None) => {
            tracing::debug!(%user_id, %channel_id, "ignoring typing.start from non-member");
            return;
        }
        Err(error) => {
            tracing::warn!(%error, %user_id, "failed to check membership for typing.start");
            return;
        }
    }
    if channel.kind != DomainChannelKind::Text {
        tracing::debug!(%user_id, %channel_id, "ignoring typing.start for non-text channel");
        return;
    }
    if state.typing.allow(user_id, channel_id) {
        publish_typing_started(state, channel.community_id, channel_id, user_id).await;
    }
}

/// Per-connection WebSocket task.
async fn handle_socket(state: AppState, user_id: Uuid, mut socket: WebSocket) {
    let connection_id = Uuid::new_v4();
    let connect_outcome = state.presence.connect(user_id, connection_id);

    // Co-members drive both the ready presence filter and online broadcast.
    let co_member_ids = match state.communities.co_member_ids(user_id).await {
        Ok(ids) => ids,
        Err(error) => {
            tracing::warn!(
                %error,
                %user_id,
                "failed to load co-members for ready/presence; falling back to self"
            );
            vec![user_id]
        }
    };

    let ready = match build_ready_payload(&state, user_id, &co_member_ids).await {
        Ok(ready) => ready,
        Err(error) => {
            tracing::error!(%error, %user_id, "failed to build ready snapshot; closing WS");
            state.presence.disconnect(user_id, connection_id);
            return;
        }
    };

    let ready_json = match serde_json::to_string(&ServerEvent::Ready(ready)) {
        Ok(json) => json,
        Err(error) => {
            tracing::error!(%error, %user_id, "failed to serialize ready event; closing WS");
            state.presence.disconnect(user_id, connection_id);
            return;
        }
    };

    if socket.send(Message::Text(ready_json.into())).await.is_err() {
        tracing::debug!(%user_id, "failed to send ready frame; closing WS");
        state.presence.disconnect(user_id, connection_id);
        return;
    }

    if connect_outcome.became_online {
        publish_presence_to_co_members(
            state.event_bus.as_ref(),
            user_id,
            PresenceStatus::Online,
            co_member_ids,
        );
    }

    // Subscribe after publishing the online transition: this new connection
    // already knows it is online from `ready`, while the user's other
    // connections (already subscribed) receive the online event.
    let mut events = state.event_bus.subscribe();

    let ping_interval = state.ws_ping_interval.max(Duration::from_millis(1));
    let pong_timeout = state.ws_pong_timeout.max(Duration::from_millis(1));
    let mut ping_timer = interval_at(TokioInstant::now() + ping_interval, ping_interval);
    ping_timer.set_missed_tick_behavior(MissedTickBehavior::Delay);

    let mut last_seen = TokioInstant::now();
    let timeout = sleep_until(last_seen + pong_timeout);
    tokio::pin!(timeout);

    loop {
        tokio::select! {
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        last_seen = TokioInstant::now();
                        handle_client_text(&state, user_id, text.as_str()).await;
                    }
                    Some(Ok(Message::Binary(_))) => {
                        last_seen = TokioInstant::now();
                        tracing::debug!(%user_id, "ignoring binary WS frame");
                    }
                    Some(Ok(Message::Ping(_))) => {
                        // axum automatically responds to Ping with Pong.
                        last_seen = TokioInstant::now();
                    }
                    Some(Ok(Message::Pong(_))) => {
                        last_seen = TokioInstant::now();
                    }
                    Some(Ok(Message::Close(frame))) => {
                        tracing::debug!(%user_id, ?frame, "WS client closed connection");
                        break;
                    }
                    Some(Err(error)) => {
                        tracing::debug!(%error, %user_id, "WS receive error");
                        break;
                    }
                    None => break,
                }
                timeout.as_mut().reset(last_seen + pong_timeout);
            }
            event = events.recv() => {
                match event {
                    Ok(message) => {
                        if !message.is_for(user_id) {
                            continue;
                        }
                        let text = match serde_json::to_string(&message.event) {
                            Ok(text) => text,
                            Err(error) => {
                                tracing::warn!(%error, %user_id, "failed to serialize WS event");
                                continue;
                            }
                        };
                        if socket.send(Message::Text(text.into())).await.is_err() {
                            tracing::debug!(%user_id, "failed to send WS event; closing WS");
                            break;
                        }
                    }
                    Err(RecvError::Lagged(skipped)) => {
                        // Slow consumer: close so the client reconnects and
                        // rebuilds state from a fresh ready snapshot / REST.
                        tracing::warn!(%user_id, skipped, "WS subscriber lagged; closing connection");
                        break;
                    }
                    Err(RecvError::Closed) => break,
                }
            }
            _ = ping_timer.tick() => {
                if socket.send(Message::Ping(Vec::new().into())).await.is_err() {
                    tracing::debug!(%user_id, "failed to send WS ping; closing WS");
                    break;
                }
            }
            _ = &mut timeout => {
                tracing::debug!(
                    %user_id,
                    timeout_ms = pong_timeout.as_millis() as u64,
                    "WS heartbeat timeout with no inbound frame; closing connection"
                );
                break;
            }
        }
    }

    let disconnect_outcome = state.presence.disconnect(user_id, connection_id);
    tracing::debug!(
        %user_id,
        %connection_id,
        went_offline_now = disconnect_outcome.went_offline_now,
        "WS connection closed"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowlist() -> Vec<HeaderValue> {
        vec![
            HeaderValue::from_static("http://localhost:1420"),
            HeaderValue::from_static("tauri://localhost"),
        ]
    }

    #[test]
    fn origin_allowed_requires_absent_or_allowlisted_origin() {
        let allowed = allowlist();
        assert!(origin_allowed(&allowed, None));
        assert!(origin_allowed(
            &allowed,
            Some(&HeaderValue::from_static("http://localhost:1420"))
        ));
        assert!(origin_allowed(
            &allowed,
            Some(&HeaderValue::from_static("tauri://localhost"))
        ));
        assert!(origin_allowed(
            &allowed,
            Some(&HeaderValue::from_static("HTTP://LOCALHOST:1420"))
        ));
        assert!(!origin_allowed(
            &allowed,
            Some(&HeaderValue::from_static("https://evil.example.com"))
        ));
        assert!(!origin_allowed(
            &allowed,
            Some(&HeaderValue::from_static("http://localhost:1421"))
        ));
        assert!(!origin_allowed(
            &[],
            Some(&HeaderValue::from_static("http://localhost:1420"))
        ));
        let non_utf8 = HeaderValue::from_bytes(&[0xff]).expect("obs-text header value");
        assert!(!origin_allowed(&allowed, Some(&non_utf8)));
    }
}
