//! In-memory voice participant state, fed by verified LiveKit webhooks.
//!
//! Not persisted: LiveKit is the source of truth for who is in a room. The
//! store sits behind [`VoiceStateStore`] so a Redis-backed adapter can replace
//! it later.

use std::collections::HashMap;
use std::fmt;
use std::sync::Mutex;

use uuid::Uuid;
use vimto_common::{VoiceParticipant, VoiceState};

/// Channel-keyed voice participant registry.
pub trait VoiceStateStore: fmt::Debug + Send + Sync {
    /// Insert or update a participant by identity, returning the channel's
    /// ordered participant list.
    fn participant_joined(
        &self,
        channel_id: Uuid,
        participant: VoiceParticipant,
    ) -> Vec<VoiceParticipant>;

    /// Remove a participant identity, returning the remaining ordered list.
    fn participant_left(&self, channel_id: Uuid, identity: &str) -> Vec<VoiceParticipant>;

    /// Clear a channel's voice state (room finished). Returns `true` if the
    /// channel had any state to clear.
    fn room_finished(&self, channel_id: Uuid) -> bool;

    /// Current participants for a channel, ordered `joined_at ASC, identity ASC`.
    fn participants(&self, channel_id: Uuid) -> Vec<VoiceParticipant>;

    /// Snapshot for a set of channels: only non-empty channels, ordered
    /// `channel_id ASC`, participants ordered `joined_at ASC, identity ASC`.
    fn snapshot_for(&self, channel_ids: &[Uuid]) -> Vec<VoiceState>;
}

fn sort_participants(mut participants: Vec<VoiceParticipant>) -> Vec<VoiceParticipant> {
    participants.sort_by(|a, b| {
        a.joined_at
            .cmp(&b.joined_at)
            .then_with(|| a.identity.cmp(&b.identity))
    });
    participants
}

#[derive(Debug, Default)]
struct StoreState {
    rooms: HashMap<Uuid, HashMap<String, VoiceParticipant>>,
}

/// In-process voice state store.
#[derive(Debug, Default)]
pub struct InMemoryVoiceStateStore {
    state: Mutex<StoreState>,
}

impl InMemoryVoiceStateStore {
    /// Create an empty store.
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, StoreState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl VoiceStateStore for InMemoryVoiceStateStore {
    fn participant_joined(
        &self,
        channel_id: Uuid,
        participant: VoiceParticipant,
    ) -> Vec<VoiceParticipant> {
        let mut state = self.lock();
        let room = state.rooms.entry(channel_id).or_default();
        room.insert(participant.identity.clone(), participant);
        sort_participants(room.values().cloned().collect())
    }

    fn participant_left(&self, channel_id: Uuid, identity: &str) -> Vec<VoiceParticipant> {
        let mut state = self.lock();
        let Some(room) = state.rooms.get_mut(&channel_id) else {
            return Vec::new();
        };
        room.remove(identity);
        let remaining = sort_participants(room.values().cloned().collect());
        if remaining.is_empty() {
            state.rooms.remove(&channel_id);
        }
        remaining
    }

    fn room_finished(&self, channel_id: Uuid) -> bool {
        self.lock().rooms.remove(&channel_id).is_some()
    }

    fn participants(&self, channel_id: Uuid) -> Vec<VoiceParticipant> {
        let state = self.lock();
        let Some(room) = state.rooms.get(&channel_id) else {
            return Vec::new();
        };
        sort_participants(room.values().cloned().collect())
    }

    fn snapshot_for(&self, channel_ids: &[Uuid]) -> Vec<VoiceState> {
        let mut ids: Vec<Uuid> = channel_ids.to_vec();
        ids.sort_unstable();
        ids.dedup();
        let state = self.lock();
        let mut snapshot = Vec::new();
        for channel_id in ids {
            let Some(room) = state.rooms.get(&channel_id) else {
                continue;
            };
            if room.is_empty() {
                continue;
            }
            snapshot.push(VoiceState {
                channel_id,
                participants: sort_participants(room.values().cloned().collect()),
            });
        }
        snapshot
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};

    use super::*;

    fn participant(identity: &str, name: &str, joined_secs: i64) -> VoiceParticipant {
        VoiceParticipant {
            identity: identity.to_owned(),
            user_id: Uuid::parse_str(identity).ok(),
            name: Some(name.to_owned()),
            joined_at: DateTime::from_timestamp(1_800_000_000 + joined_secs, 0).expect("time"),
        }
    }

    #[test]
    fn join_leave_upsert_and_unknown_channel() {
        let store = InMemoryVoiceStateStore::new();
        let channel = Uuid::now_v7();
        let unknown = Uuid::now_v7();
        let alice_id = Uuid::now_v7();
        let bob_id = Uuid::now_v7();

        assert!(store.participants(channel).is_empty());
        assert!(store.participants(unknown).is_empty());
        assert!(store.participant_left(unknown, "x").is_empty());
        assert!(!store.room_finished(unknown));

        // Join Alice, then duplicate join is an idempotent upsert.
        let alice = participant(&alice_id.to_string(), "Alice", 20);
        let after = store.participant_joined(channel, alice.clone());
        assert_eq!(after, vec![alice.clone()]);
        let after_dup = store.participant_joined(channel, alice.clone());
        assert_eq!(after_dup, vec![alice.clone()]);

        // Bob joins with an earlier joined_at, so ordering is joined_at ASC.
        let bob = participant(&bob_id.to_string(), "Bob", 10);
        let after_bob = store.participant_joined(channel, bob.clone());
        assert_eq!(after_bob, vec![bob.clone(), alice.clone()]);
        assert_eq!(
            store.participants(channel),
            vec![bob.clone(), alice.clone()]
        );

        // Upsert by identity replaces rather than duplicates.
        let alice_renamed = participant(&alice_id.to_string(), "Alice Renamed", 20);
        let after_rename = store.participant_joined(channel, alice_renamed.clone());
        assert_eq!(after_rename.len(), 2);
        assert_eq!(after_rename[1].name.as_deref(), Some("Alice Renamed"));

        // Leaving removes only that identity; unknown identity is a no-op.
        assert_eq!(store.participant_left(channel, "ghost").len(), 2);
        let after_leave = store.participant_left(channel, &bob.identity);
        assert_eq!(after_leave, vec![alice_renamed]);

        // Removing the last participant clears channel state.
        assert!(
            store
                .participant_left(channel, &alice_id.to_string())
                .is_empty()
        );
        assert!(store.participants(channel).is_empty());
        assert!(!store.room_finished(channel));
    }

    #[test]
    fn ties_break_by_identity_and_snapshot_orders_channels() {
        let store = InMemoryVoiceStateStore::new();
        let channel_high = Uuid::from_u128(2);
        let channel_low = Uuid::from_u128(1);
        let channel_empty = Uuid::from_u128(3);

        // Same joined_at: identity ASC.
        let b = participant("b-identity", "Bee", 5);
        let a = participant("a-identity", "Ay", 5);
        let after_b = store.participant_joined(channel_high, b.clone());
        let after_a = store.participant_joined(channel_high, a.clone());
        assert_eq!(after_b, vec![b.clone()]);
        assert_eq!(after_a, vec![a.clone(), b.clone()]);

        let low = participant("low-user", "Low", 1);
        store.participant_joined(channel_low, low.clone());

        // Snapshot only includes non-empty channels, ordered channel_id ASC.
        let snapshot =
            store.snapshot_for(&[channel_high, channel_empty, channel_low, channel_high]);
        assert_eq!(snapshot.len(), 2);
        assert_eq!(snapshot[0].channel_id, channel_low);
        assert_eq!(snapshot[0].participants, vec![low]);
        assert_eq!(snapshot[1].channel_id, channel_high);
        assert_eq!(snapshot[1].participants, vec![a, b]);
        assert!(store.snapshot_for(&[channel_empty]).is_empty());
        assert!(store.snapshot_for(&[]).is_empty());
    }

    #[test]
    fn room_finished_clears_state_and_reports_whether_anything_was_cleared() {
        let store = InMemoryVoiceStateStore::new();
        let channel = Uuid::now_v7();
        let participant = participant("u1", "User One", 0);
        store.participant_joined(channel, participant);
        assert!(store.room_finished(channel));
        assert!(store.participants(channel).is_empty());
        assert!(!store.room_finished(channel));
    }

    #[test]
    fn non_uuid_identity_yields_none_user_id_via_parser_semantics() {
        // VoiceStateStore stores participants verbatim; user_id parsing is done
        // by webhook payload parsing. Verify an identity without UUID is kept.
        let store = InMemoryVoiceStateStore::new();
        let channel = Uuid::now_v7();
        let p = VoiceParticipant {
            identity: "not-a-uuid".to_owned(),
            user_id: None,
            name: None,
            joined_at: Utc::now(),
        };
        let after = store.participant_joined(channel, p.clone());
        assert_eq!(after, vec![p]);
        assert_eq!(after[0].user_id, None);
    }
}
