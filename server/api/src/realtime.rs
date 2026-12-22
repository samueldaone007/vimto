//! Realtime event publication helpers.
//!
//! Phase 2 REST mutations call these helpers after their database
//! transaction has committed. Publication is best-effort: missing recipients
//! or transport errors are logged and never fail the REST request.

use chrono::{DateTime, Utc};
use uuid::Uuid;
use vimto_common::{
    CallAcceptedPayload, CallDeclinedPayload, CallEndReason, CallEndedPayload, CallRingPayload,
    Channel, ChannelCreatedPayload, ChannelDeletedPayload, ChannelUpdatedPayload,
    CommunityDeletedPayload, CommunityMemberJoinedPayload, CommunityMemberRemovedPayload,
    CommunityMemberUpdatedPayload, CommunityUpdatedPayload, DirectMessage, DmMessageCreatedPayload,
    DmMessageDeletedPayload, DmMessageUpdatedPayload, DmTypingStartedPayload,
    FriendRequestCreatedPayload, Friendship, FriendshipCreatedPayload, FriendshipRemovedPayload,
    Message, MessageCreatedPayload, MessageDeletedPayload, MessageUpdatedPayload, PresenceStatus,
    PresenceUpdatedPayload, Role as DtoRole, ServerEvent, TypingStartedPayload, VoiceParticipant,
    VoiceStateUpdatedPayload,
};
use vimto_communities::{CommunitiesService, Role as DomainRole};
use vimto_presence::EventBus;

use crate::AppState;

/// Convert a domain role to its wire DTO.
pub(crate) fn dto_role(role: DomainRole) -> DtoRole {
    match role {
        DomainRole::Owner => DtoRole::Owner,
        DomainRole::Admin => DtoRole::Admin,
        DomainRole::Member => DtoRole::Member,
    }
}

/// Sort and deduplicate recipients so every user appears at most once.
pub(crate) fn dedup_recipients(mut recipients: Vec<Uuid>) -> Vec<Uuid> {
    recipients.sort_unstable();
    recipients.dedup();
    recipients
}

/// Ensure `user_id` is part of the presence audience.
pub(crate) fn presence_recipients_or_self(mut co_members: Vec<Uuid>, user_id: Uuid) -> Vec<Uuid> {
    co_members.push(user_id);
    dedup_recipients(co_members)
}

/// Publish an event to an explicit recipient list (deduplicated).
pub(crate) fn publish_to_recipients(state: &AppState, recipients: Vec<Uuid>, event: ServerEvent) {
    let recipients = dedup_recipients(recipients);
    if recipients.is_empty() {
        return;
    }
    state.event_bus.publish(recipients, event);
}

/// Publish an event to every current member of a community.
pub(crate) async fn publish_to_community(state: &AppState, community_id: Uuid, event: ServerEvent) {
    match state.communities.member_ids(community_id).await {
        Ok(ids) => publish_to_recipients(state, ids, event),
        Err(error) => {
            tracing::warn!(%error, %community_id, event = %event, "failed to load community members; dropping realtime event");
        }
    }
}

/// Publish `community.member.joined` after a community creation or join.
/// Recipients are all current members (including the new member).
pub(crate) async fn publish_community_member_joined(
    state: &AppState,
    community_id: Uuid,
    member_id: Uuid,
    role: DtoRole,
) {
    let members = match state
        .communities
        .list_members(member_id, community_id)
        .await
    {
        Ok(members) => members,
        Err(error) => {
            tracing::warn!(%error, %community_id, %member_id, "failed to load members for community.member.joined");
            return;
        }
    };
    let Some(member) = members.iter().find(|m| m.user.id == member_id) else {
        tracing::warn!(%community_id, %member_id, "new member missing from member list; dropping community.member.joined");
        return;
    };
    let recipients: Vec<Uuid> = members.iter().map(|m| m.user.id).collect();
    publish_to_recipients(
        state,
        recipients,
        ServerEvent::CommunityMemberJoined(CommunityMemberJoinedPayload {
            community_id,
            user_id: member_id,
            role,
            joined_at: member.joined_at,
        }),
    );
}

/// Publish `community.member.removed` after a leave or kick. Recipients are
/// the remaining members plus the removed user (so their other connections
/// drop the community too).
pub(crate) async fn publish_community_member_removed(
    state: &AppState,
    community_id: Uuid,
    removed_user_id: Uuid,
) {
    let mut recipients = match state.communities.member_ids(community_id).await {
        Ok(ids) => ids,
        Err(error) => {
            tracing::warn!(%error, %community_id, "failed to load remaining members for community.member.removed");
            Vec::new()
        }
    };
    recipients.push(removed_user_id);
    publish_to_recipients(
        state,
        recipients,
        ServerEvent::CommunityMemberRemoved(CommunityMemberRemovedPayload {
            community_id,
            user_id: removed_user_id,
        }),
    );
}

/// Publish `community.member.updated` after a role change or ownership
/// transfer. A transfer emits two events: the previous owner as `admin` and
/// the new owner as `owner`. Self same-role no-ops publish nothing.
pub(crate) async fn publish_member_role_updated(
    state: &AppState,
    community_id: Uuid,
    actor_id: Uuid,
    target_user_id: Uuid,
    new_role: DomainRole,
) {
    let changes: Vec<(Uuid, DtoRole)> = if target_user_id == actor_id {
        // A successful self role change is always a same-role no-op.
        Vec::new()
    } else if new_role == DomainRole::Owner {
        vec![(actor_id, DtoRole::Admin), (target_user_id, DtoRole::Owner)]
    } else {
        vec![(target_user_id, dto_role(new_role))]
    };
    if changes.is_empty() {
        return;
    }
    let recipients = match state.communities.member_ids(community_id).await {
        Ok(ids) => ids,
        Err(error) => {
            tracing::warn!(%error, %community_id, "failed to load members for community.member.updated");
            return;
        }
    };
    for (user_id, role) in changes {
        publish_to_recipients(
            state,
            recipients.clone(),
            ServerEvent::CommunityMemberUpdated(CommunityMemberUpdatedPayload {
                community_id,
                user_id,
                role,
            }),
        );
    }
}

/// Publish `community.updated { community_id }` to all current members.
pub(crate) async fn publish_community_updated(state: &AppState, community_id: Uuid) {
    publish_to_community(
        state,
        community_id,
        ServerEvent::CommunityUpdated(CommunityUpdatedPayload { community_id }),
    )
    .await;
}

/// Publish `community.deleted { community_id }` to the gathered former
/// members (the community row no longer exists when this runs).
pub(crate) fn publish_community_deleted(
    state: &AppState,
    community_id: Uuid,
    former_member_ids: Vec<Uuid>,
) {
    publish_to_recipients(
        state,
        former_member_ids,
        ServerEvent::CommunityDeleted(CommunityDeletedPayload { community_id }),
    );
}

/// Publish `channel.created` to all community members.
pub(crate) async fn publish_channel_created(state: &AppState, channel: Channel) {
    let community_id = channel.community_id;
    publish_to_community(
        state,
        community_id,
        ServerEvent::ChannelCreated(ChannelCreatedPayload { channel }),
    )
    .await;
}

/// Publish `channel.updated` to all community members.
pub(crate) async fn publish_channel_updated(state: &AppState, channel: Channel) {
    let community_id = channel.community_id;
    publish_to_community(
        state,
        community_id,
        ServerEvent::ChannelUpdated(ChannelUpdatedPayload { channel }),
    )
    .await;
}

/// Publish `channel.deleted` to all community members.
pub(crate) async fn publish_channel_deleted(
    state: &AppState,
    channel_id: Uuid,
    community_id: Uuid,
) {
    publish_to_community(
        state,
        community_id,
        ServerEvent::ChannelDeleted(ChannelDeletedPayload {
            id: channel_id,
            community_id,
        }),
    )
    .await;
}

/// Publish `typing.started` to all members of `community_id` except the
/// sender (all of the sender's connections are excluded).
pub(crate) async fn publish_typing_started(
    state: &AppState,
    community_id: Uuid,
    channel_id: Uuid,
    sender_id: Uuid,
) {
    match state.communities.member_ids(community_id).await {
        Ok(ids) => {
            let recipients: Vec<Uuid> = ids
                .into_iter()
                .filter(|user_id| *user_id != sender_id)
                .collect();
            publish_to_recipients(
                state,
                recipients,
                ServerEvent::TypingStarted(TypingStartedPayload {
                    channel_id,
                    user_id: sender_id,
                }),
            );
        }
        Err(error) => {
            tracing::warn!(
                %error,
                %community_id,
                "failed to load community members for typing.started"
            );
        }
    }
}

/// Publish `message.created` to all community members.
pub(crate) async fn publish_message_created(
    state: &AppState,
    community_id: Uuid,
    message: Message,
) {
    publish_to_community(
        state,
        community_id,
        ServerEvent::MessageCreated(MessageCreatedPayload { message }),
    )
    .await;
}

/// Publish `message.updated` to all community members.
pub(crate) async fn publish_message_updated(
    state: &AppState,
    community_id: Uuid,
    message: Message,
) {
    publish_to_community(
        state,
        community_id,
        ServerEvent::MessageUpdated(MessageUpdatedPayload { message }),
    )
    .await;
}

/// Publish `message.deleted` (tombstone) to all community members.
pub(crate) async fn publish_message_deleted(
    state: &AppState,
    community_id: Uuid,
    id: Uuid,
    channel_id: Uuid,
    deleted_at: DateTime<Utc>,
) {
    publish_to_community(
        state,
        community_id,
        ServerEvent::MessageDeleted(MessageDeletedPayload {
            id,
            channel_id,
            deleted_at,
        }),
    )
    .await;
}

/// Publish `voice.state.updated` to all members of the channel's community.
pub(crate) async fn publish_voice_state_updated(
    state: &AppState,
    community_id: Uuid,
    channel_id: Uuid,
    participants: Vec<VoiceParticipant>,
) {
    publish_to_community(
        state,
        community_id,
        ServerEvent::VoiceStateUpdated(VoiceStateUpdatedPayload {
            channel_id,
            participants,
        }),
    )
    .await;
}

/// Publish a DM event to both participants' connections.
fn publish_to_dm_participants(
    state: &AppState,
    participant_a: Uuid,
    participant_b: Uuid,
    event: ServerEvent,
) {
    publish_to_recipients(state, vec![participant_a, participant_b], event);
}

/// Publish `dm.message.created` to both participants' connections.
pub(crate) fn publish_dm_message_created(
    state: &AppState,
    participant_a: Uuid,
    participant_b: Uuid,
    message: DirectMessage,
) {
    publish_to_dm_participants(
        state,
        participant_a,
        participant_b,
        ServerEvent::DmMessageCreated(DmMessageCreatedPayload { message }),
    );
}

/// Publish `dm.message.updated` to both participants' connections.
pub(crate) fn publish_dm_message_updated(
    state: &AppState,
    participant_a: Uuid,
    participant_b: Uuid,
    message: DirectMessage,
) {
    publish_to_dm_participants(
        state,
        participant_a,
        participant_b,
        ServerEvent::DmMessageUpdated(DmMessageUpdatedPayload { message }),
    );
}

/// Publish `dm.message.deleted` to both participants' connections.
pub(crate) fn publish_dm_message_deleted(
    state: &AppState,
    participant_a: Uuid,
    participant_b: Uuid,
    id: Uuid,
    conversation_id: Uuid,
    deleted_at: DateTime<Utc>,
) {
    publish_to_dm_participants(
        state,
        participant_a,
        participant_b,
        ServerEvent::DmMessageDeleted(DmMessageDeletedPayload {
            id,
            conversation_id,
            deleted_at,
        }),
    );
}

/// Publish `dm.typing.started` to the other participant's connections only.
pub(crate) fn publish_dm_typing_started(
    state: &AppState,
    peer_id: Uuid,
    conversation_id: Uuid,
    user_id: Uuid,
) {
    publish_to_recipients(
        state,
        vec![peer_id],
        ServerEvent::DmTypingStarted(DmTypingStartedPayload {
            conversation_id,
            user_id,
        }),
    );
}

/// Publish `call.ring` to all of the callee's connections only.
pub(crate) fn publish_call_ring(
    state: &AppState,
    callee_id: Uuid,
    call_id: Uuid,
    caller_id: Uuid,
    video: bool,
) {
    publish_to_recipients(
        state,
        vec![callee_id],
        ServerEvent::CallRing(CallRingPayload {
            call_id,
            caller_id,
            callee_id,
            video,
        }),
    );
}

/// Publish a call event to both participants' connections (deduplicated).
fn publish_call_to_participants(
    state: &AppState,
    caller_id: Uuid,
    callee_id: Uuid,
    event: ServerEvent,
) {
    publish_to_recipients(state, vec![caller_id, callee_id], event);
}

/// Publish `call.accepted` to both participants' connections.
pub(crate) fn publish_call_accepted(
    state: &AppState,
    caller_id: Uuid,
    callee_id: Uuid,
    call_id: Uuid,
) {
    publish_call_to_participants(
        state,
        caller_id,
        callee_id,
        ServerEvent::CallAccepted(CallAcceptedPayload { call_id }),
    );
}

/// Publish `call.declined` to both participants' connections.
pub(crate) fn publish_call_declined(
    state: &AppState,
    caller_id: Uuid,
    callee_id: Uuid,
    call_id: Uuid,
) {
    publish_call_to_participants(
        state,
        caller_id,
        callee_id,
        ServerEvent::CallDeclined(CallDeclinedPayload { call_id }),
    );
}

/// Publish `call.ended` to both participants' connections.
pub(crate) fn publish_call_ended(
    state: &AppState,
    caller_id: Uuid,
    callee_id: Uuid,
    call_id: Uuid,
    reason: CallEndReason,
) {
    publish_call_to_participants(
        state,
        caller_id,
        callee_id,
        ServerEvent::CallEnded(CallEndedPayload { call_id, reason }),
    );
}

/// Publish `friend.request.created` to the recipient only.
pub(crate) fn publish_friend_request_created(
    state: &AppState,
    id: Uuid,
    from_user_id: Uuid,
    to_user_id: Uuid,
    created_at: DateTime<Utc>,
) {
    publish_to_recipients(
        state,
        vec![to_user_id],
        ServerEvent::FriendRequestCreated(FriendRequestCreatedPayload {
            id,
            from_user_id,
            to_user_id,
            created_at,
        }),
    );
}

/// Publish `friendship.created` to both participants (all their connections).
pub(crate) fn publish_friendship_created(state: &AppState, friendship: Friendship) {
    let recipients = vec![friendship.user_a, friendship.user_b];
    publish_to_recipients(
        state,
        recipients,
        ServerEvent::FriendshipCreated(FriendshipCreatedPayload { friendship }),
    );
}

/// Publish `friendship.removed` to both participants (all their connections).
pub(crate) fn publish_friendship_removed(state: &AppState, user_a: Uuid, user_b: Uuid) {
    publish_to_recipients(
        state,
        vec![user_a, user_b],
        ServerEvent::FriendshipRemoved(FriendshipRemovedPayload { user_a, user_b }),
    );
}

/// Publish a presence transition to `user_id`'s co-members (including the
/// user themself), resolving recipients via a database lookup. Used by the
/// presence store's offline-grace callback.
pub(crate) async fn publish_presence_status(
    communities: &CommunitiesService,
    event_bus: &dyn EventBus,
    user_id: Uuid,
    status: PresenceStatus,
) {
    let co_members = match communities.co_member_ids(user_id).await {
        Ok(ids) => ids,
        Err(error) => {
            tracing::warn!(%error, %user_id, "failed to resolve presence recipients; notifying self only");
            vec![user_id]
        }
    };
    let recipients = presence_recipients_or_self(co_members, user_id);
    event_bus.publish(
        recipients,
        ServerEvent::PresenceUpdated(PresenceUpdatedPayload { user_id, status }),
    );
}

/// Publish a presence transition when co-members are already known (used for
/// the online transition right after a `ready` snapshot is built).
pub(crate) fn publish_presence_to_co_members(
    event_bus: &dyn EventBus,
    user_id: Uuid,
    status: PresenceStatus,
    co_members: Vec<Uuid>,
) {
    let recipients = presence_recipients_or_self(co_members, user_id);
    event_bus.publish(
        recipients,
        ServerEvent::PresenceUpdated(PresenceUpdatedPayload { user_id, status }),
    );
}
