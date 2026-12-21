//! Media admin abstraction behind a trait so tests can use a mock/no-op
//! implementation while production uses the real LiveKit RoomService client.
//!
//! The real implementation uses `livekit-api`'s `RoomClient::delete_room`,
//! which signs a short-lived admin JWT and calls LiveKit's `DeleteRoom` RPC.
//! The configured public `LIVEKIT_URL` uses `ws://`/`wss://`; the RoomService
//! host is the corresponding `http://`/`https://` origin.

use std::fmt;
use std::future::Future;
use std::pin::Pin;

/// Boxed `Send` future used by the object-safe [`MediaAdmin`] trait.
pub type MediaFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Media server administration calls made by the API (best effort).
pub trait MediaAdmin: fmt::Debug + Send + Sync {
    /// Delete/close a LiveKit room by name (ends the room and disconnects
    /// participants).
    fn delete_room<'a>(&'a self, room: &'a str) -> MediaFuture<'a, Result<(), String>>;
}

/// No-op media admin for tests and environments without a media server.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoopMediaAdmin;

impl MediaAdmin for NoopMediaAdmin {
    fn delete_room<'a>(&'a self, _room: &'a str) -> MediaFuture<'a, Result<(), String>> {
        Box::pin(async { Ok(()) })
    }
}

/// Convert the public LiveKit signaling URL (`ws://` or `wss://`) into the
/// RoomService HTTP(S) endpoint (`http://` or `https://`).
pub fn room_service_host(livekit_url: &str) -> String {
    let trimmed = livekit_url.trim().trim_end_matches('/');
    if let Some(rest) = trimmed.strip_prefix("ws://") {
        format!("http://{rest}")
    } else if let Some(rest) = trimmed.strip_prefix("wss://") {
        format!("https://{rest}")
    } else {
        trimmed.to_owned()
    }
}

/// Real LiveKit RoomService-backed media admin.
#[derive(Clone)]
pub struct LiveKitMediaAdmin {
    host: String,
    api_key: String,
    api_secret: String,
}

impl fmt::Debug for LiveKitMediaAdmin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LiveKitMediaAdmin")
            .field("host", &self.host)
            .field("api_key", &self.api_key)
            .field("api_secret", &"[redacted]")
            .finish()
    }
}

impl LiveKitMediaAdmin {
    /// Create the admin client from the public LiveKit URL and API credentials.
    pub fn new(livekit_url: &str, api_key: &str, api_secret: &str) -> Self {
        Self {
            host: room_service_host(livekit_url),
            api_key: api_key.to_owned(),
            api_secret: api_secret.to_owned(),
        }
    }

    /// RoomService HTTP(S) host derived from `LIVEKIT_URL`.
    pub fn host(&self) -> &str {
        &self.host
    }
}

impl MediaAdmin for LiveKitMediaAdmin {
    fn delete_room<'a>(&'a self, room: &'a str) -> MediaFuture<'a, Result<(), String>> {
        Box::pin(async move {
            let client = livekit_api::services::room::RoomClient::with_api_key(
                &self.host,
                &self.api_key,
                &self.api_secret,
            );
            client
                .delete_room(room)
                .await
                .map_err(|error| error.to_string())
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    #[derive(Debug, Default)]
    struct MockMediaAdmin {
        calls: Mutex<Vec<String>>,
        fail: bool,
    }

    impl MockMediaAdmin {
        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl MediaAdmin for MockMediaAdmin {
        fn delete_room<'a>(&'a self, room: &'a str) -> MediaFuture<'a, Result<(), String>> {
            let room = room.to_owned();
            Box::pin(async move {
                self.calls.lock().unwrap().push(room);
                if self.fail {
                    Err("mock delete_room failure".to_owned())
                } else {
                    Ok(())
                }
            })
        }
    }

    #[test]
    fn room_service_host_maps_ws_schemes_to_http() {
        assert_eq!(
            room_service_host("ws://127.0.0.1:7880"),
            "http://127.0.0.1:7880"
        );
        assert_eq!(
            room_service_host("wss://livekit.example.com"),
            "https://livekit.example.com"
        );
        assert_eq!(
            room_service_host("wss://livekit.example.com/"),
            "https://livekit.example.com"
        );
        assert_eq!(
            room_service_host("http://localhost:7880"),
            "http://localhost:7880"
        );
        let admin = LiveKitMediaAdmin::new(
            "ws://127.0.0.1:7880",
            "devkey",
            "vimto_dev_livekit_secret_0123456789abcdef",
        );
        assert_eq!(admin.host(), "http://127.0.0.1:7880");
        let debug = format!("{admin:?}");
        assert!(!debug.contains("vimto_dev_livekit_secret"));
        assert!(debug.contains("[redacted]"));
    }

    #[tokio::test]
    async fn mock_and_noop_media_admin_implementations() {
        let mock = Arc::new(MockMediaAdmin::default());
        let admin: Arc<dyn MediaAdmin> = mock.clone();
        admin.delete_room("ch:one").await.expect("mock ok");
        admin.delete_room("ch:two").await.expect("mock ok");
        assert_eq!(mock.calls(), vec!["ch:one", "ch:two"]);

        let failing = MockMediaAdmin {
            calls: Mutex::new(Vec::new()),
            fail: true,
        };
        let result = failing.delete_room("ch:fail").await;
        assert!(result.is_err());
        assert_eq!(failing.calls(), vec!["ch:fail"]);

        let noop = NoopMediaAdmin;
        assert!(noop.delete_room("ch:anything").await.is_ok());
    }
}
