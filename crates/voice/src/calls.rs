//! In-memory 1:1 call registry.
//!
//! Calls are ephemeral and never persisted: LiveKit is the media plane and
//! this registry is the single-instance control-plane record of who is ringing
//! or in an accepted call. Terminal transitions remove the call immediately,
//! so later operations on the same id return [`CallError::NotFound`].
//! All transitions happen under one mutex so busy checks and role/state checks
//! are atomic.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use chrono::Utc;
use uuid::Uuid;
use vimto_common::{Call, CallState};

use crate::error::CallError;

/// In-process registry of active (ringing or accepted) calls.
#[derive(Debug, Default)]
pub struct CallRegistry {
    calls: Mutex<HashMap<Uuid, Call>>,
}

impl CallRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Uuid, Call>> {
        self.calls
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Create a ringing call. Fails if the caller or callee is already in an
    /// active call; the caller check runs first.
    pub fn create(&self, caller_id: Uuid, callee_id: Uuid, video: bool) -> Result<Call, CallError> {
        let mut calls = self.lock();
        if calls
            .values()
            .any(|call| call.caller_id == caller_id || call.callee_id == caller_id)
        {
            return Err(CallError::CallerBusy);
        }
        if calls
            .values()
            .any(|call| call.caller_id == callee_id || call.callee_id == callee_id)
        {
            return Err(CallError::CalleeBusy);
        }
        let call = Call {
            id: Uuid::now_v7(),
            caller_id,
            callee_id,
            video,
            state: CallState::Ringing,
            created_at: Utc::now(),
            accepted_at: None,
        };
        calls.insert(call.id, call.clone());
        Ok(call)
    }

    /// Accept a ringing call as the callee. Sets `state = accepted` and
    /// `accepted_at`; any ring timer that later calls [`Self::expire_if_ringing`]
    /// becomes a no-op.
    pub fn accept(&self, call_id: Uuid, actor: Uuid) -> Result<Call, CallError> {
        let mut calls = self.lock();
        let call = calls.get_mut(&call_id).ok_or(CallError::NotFound)?;
        if actor != call.caller_id && actor != call.callee_id {
            return Err(CallError::NotFound);
        }
        if actor != call.callee_id {
            return Err(CallError::Forbidden(
                "Only the callee can accept this call".to_owned(),
            ));
        }
        if call.state != CallState::Ringing {
            return Err(CallError::Conflict("Call is no longer ringing".to_owned()));
        }
        call.state = CallState::Accepted;
        call.accepted_at = Some(Utc::now());
        Ok(call.clone())
    }

    /// Decline a ringing call as the callee, removing it from the registry.
    pub fn decline(&self, call_id: Uuid, actor: Uuid) -> Result<Call, CallError> {
        let mut calls = self.lock();
        let call = calls.get(&call_id).ok_or(CallError::NotFound)?;
        if actor != call.caller_id && actor != call.callee_id {
            return Err(CallError::NotFound);
        }
        if actor != call.callee_id {
            return Err(CallError::Forbidden(
                "Only the callee can decline this call".to_owned(),
            ));
        }
        if call.state != CallState::Ringing {
            return Err(CallError::Conflict("Call is no longer ringing".to_owned()));
        }
        calls.remove(&call_id).ok_or(CallError::NotFound)
    }

    /// Cancel a ringing call as the caller, removing it from the registry.
    pub fn cancel(&self, call_id: Uuid, actor: Uuid) -> Result<Call, CallError> {
        let mut calls = self.lock();
        let call = calls.get(&call_id).ok_or(CallError::NotFound)?;
        if actor != call.caller_id && actor != call.callee_id {
            return Err(CallError::NotFound);
        }
        if actor != call.caller_id {
            return Err(CallError::Forbidden(
                "Only the caller can cancel this call".to_owned(),
            ));
        }
        if call.state != CallState::Ringing {
            return Err(CallError::Conflict("Call is no longer ringing".to_owned()));
        }
        calls.remove(&call_id).ok_or(CallError::NotFound)
    }

    /// End an accepted call as either participant, removing it from the
    /// registry. Ending a still-ringing call is a state conflict.
    pub fn end(&self, call_id: Uuid, actor: Uuid) -> Result<Call, CallError> {
        let mut calls = self.lock();
        let call = calls.get(&call_id).ok_or(CallError::NotFound)?;
        if actor != call.caller_id && actor != call.callee_id {
            return Err(CallError::NotFound);
        }
        match call.state {
            CallState::Ringing => Err(CallError::Conflict("Call has not been accepted".to_owned())),
            CallState::Accepted => calls.remove(&call_id).ok_or(CallError::NotFound),
        }
    }

    /// Remove and return the call if and only if it still exists and is
    /// ringing. No-op (`None`) after accept or any terminal transition.
    pub fn expire_if_ringing(&self, call_id: Uuid) -> Option<Call> {
        let mut calls = self.lock();
        match calls.get(&call_id) {
            Some(call) if call.state == CallState::Ringing => calls.remove(&call_id),
            _ => None,
        }
    }

    /// Look up an active call by id.
    pub fn get(&self, call_id: Uuid) -> Option<Call> {
        self.lock().get(&call_id).cloned()
    }

    /// The active call (ringing or accepted) involving `user_id`, if any.
    pub fn active_call_for(&self, user_id: Uuid) -> Option<Call> {
        self.lock()
            .values()
            .find(|call| call.caller_id == user_id || call.callee_id == user_id)
            .cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn users() -> (Uuid, Uuid, Uuid) {
        (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7())
    }

    #[test]
    fn create_accept_end_and_lookup_transitions() {
        let registry = CallRegistry::new();
        let (caller, callee, outsider) = users();
        assert!(registry.active_call_for(caller).is_none());

        let call = registry.create(caller, callee, true).expect("create");
        assert_eq!(call.caller_id, caller);
        assert_eq!(call.callee_id, callee);
        assert!(call.video);
        assert_eq!(call.state, CallState::Ringing);
        assert!(call.accepted_at.is_none());
        assert_eq!(registry.get(call.id), Some(call.clone()));
        assert_eq!(registry.active_call_for(caller), Some(call.clone()));
        assert_eq!(registry.active_call_for(callee), Some(call.clone()));
        assert!(registry.active_call_for(outsider).is_none());

        // Only the callee can accept.
        let rejected = registry.accept(call.id, caller).expect_err("caller accept");
        assert_eq!(
            rejected,
            CallError::Forbidden("Only the callee can accept this call".to_owned())
        );
        let accepted = registry.accept(call.id, callee).expect("accept");
        assert_eq!(accepted.state, CallState::Accepted);
        assert!(accepted.accepted_at.is_some());
        assert_eq!(accepted.id, call.id);
        assert_eq!(
            registry.get(call.id).map(|c| c.state),
            Some(CallState::Accepted)
        );

        // Ring timer is a no-op after accept; call remains active.
        assert!(registry.expire_if_ringing(call.id).is_none());
        assert_eq!(
            registry.get(call.id).map(|c| c.state),
            Some(CallState::Accepted)
        );

        // Either participant can end an accepted call; it is removed.
        let ended = registry.end(call.id, caller).expect("caller end");
        assert_eq!(ended.id, call.id);
        assert_eq!(ended.state, CallState::Accepted);
        assert!(registry.get(call.id).is_none());
        assert!(registry.active_call_for(caller).is_none());
        assert!(registry.active_call_for(callee).is_none());
        for result in [
            registry.accept(call.id, callee),
            registry.decline(call.id, callee),
            registry.cancel(call.id, caller),
            registry.end(call.id, callee),
        ] {
            assert_eq!(result, Err(CallError::NotFound));
        }
        assert!(registry.expire_if_ringing(call.id).is_none());
    }

    #[test]
    fn busy_checks_apply_while_ringing_and_accepted_and_free_on_every_terminal_path() {
        let (caller, callee, third) = users();

        // Busy while ringing and accepted; freed by `end`.
        let registry = CallRegistry::new();
        let call = registry.create(caller, callee, false).expect("create");
        assert_eq!(
            registry.create(caller, third, false),
            Err(CallError::CallerBusy)
        );
        assert_eq!(
            registry.create(callee, third, false),
            Err(CallError::CallerBusy)
        );
        assert_eq!(
            registry.create(third, callee, false),
            Err(CallError::CalleeBusy)
        );
        assert_eq!(
            registry.create(third, caller, false),
            Err(CallError::CalleeBusy)
        );
        registry.accept(call.id, callee).expect("accept");
        assert_eq!(
            registry.create(caller, third, false),
            Err(CallError::CallerBusy)
        );
        assert_eq!(
            registry.create(third, callee, false),
            Err(CallError::CalleeBusy)
        );
        registry.end(call.id, callee).expect("end");
        let next = registry
            .create(caller, third, false)
            .expect("freed after end");
        registry.cancel(next.id, caller).expect("cancel");

        // Freed by `cancel`.
        let call = registry.create(caller, callee, false).expect("create");
        registry.cancel(call.id, caller).expect("cancel");
        let next = registry
            .create(callee, third, false)
            .expect("freed after cancel");

        // Freed by `decline`.
        registry.decline(next.id, third).expect("decline");
        let next = registry
            .create(caller, callee, false)
            .expect("freed after decline");

        // Freed by timeout expiry.
        let expired = registry
            .expire_if_ringing(next.id)
            .expect("ringing call expires");
        assert_eq!(expired.id, next.id);
        assert_eq!(expired.state, CallState::Ringing);
        registry
            .create(caller, third, false)
            .expect("freed after timeout");
    }

    #[test]
    fn wrong_actor_and_state_rules() {
        let registry = CallRegistry::new();
        let (caller, callee, outsider) = users();

        // Unknown id.
        let unknown = Uuid::now_v7();
        assert_eq!(registry.accept(unknown, caller), Err(CallError::NotFound));
        assert_eq!(registry.decline(unknown, callee), Err(CallError::NotFound));
        assert_eq!(registry.cancel(unknown, caller), Err(CallError::NotFound));
        assert_eq!(registry.end(unknown, caller), Err(CallError::NotFound));

        let call = registry.create(caller, callee, false).expect("create");

        // Non-participant gets NotFound for every operation (even when ringing).
        for result in [
            registry.accept(call.id, outsider),
            registry.decline(call.id, outsider),
            registry.cancel(call.id, outsider),
            registry.end(call.id, outsider),
        ] {
            assert_eq!(result, Err(CallError::NotFound));
        }

        // Wrong-role participant gets Forbidden with contract messages.
        assert_eq!(
            registry.accept(call.id, caller),
            Err(CallError::Forbidden(
                "Only the callee can accept this call".to_owned()
            ))
        );
        assert_eq!(
            registry.decline(call.id, caller),
            Err(CallError::Forbidden(
                "Only the callee can decline this call".to_owned()
            ))
        );
        assert_eq!(
            registry.cancel(call.id, callee),
            Err(CallError::Forbidden(
                "Only the caller can cancel this call".to_owned()
            ))
        );

        // Ending a ringing call is a state conflict.
        assert_eq!(
            registry.end(call.id, caller),
            Err(CallError::Conflict("Call has not been accepted".to_owned()))
        );

        // After accept, ringing-only transitions are conflicts (role checked first).
        let accepted = registry.accept(call.id, callee).expect("accept");
        assert_eq!(accepted.state, CallState::Accepted);
        assert_eq!(
            registry.accept(call.id, callee),
            Err(CallError::Conflict("Call is no longer ringing".to_owned()))
        );
        assert_eq!(
            registry.decline(call.id, callee),
            Err(CallError::Conflict("Call is no longer ringing".to_owned()))
        );
        assert_eq!(
            registry.cancel(call.id, caller),
            Err(CallError::Conflict("Call is no longer ringing".to_owned()))
        );
        assert_eq!(
            registry.accept(call.id, caller),
            Err(CallError::Forbidden(
                "Only the callee can accept this call".to_owned()
            ))
        );

        // End works from either participant; double end -> NotFound.
        registry.end(call.id, callee).expect("callee end");
        assert_eq!(registry.end(call.id, callee), Err(CallError::NotFound));
        assert_eq!(registry.end(call.id, caller), Err(CallError::NotFound));

        // Decline and cancel are earliest-terminal wins.
        let declining = registry.create(caller, callee, false).expect("create");
        registry.decline(declining.id, callee).expect("decline");
        assert_eq!(
            registry.cancel(declining.id, caller),
            Err(CallError::NotFound)
        );
        let cancelling = registry.create(caller, callee, false).expect("create");
        registry.cancel(cancelling.id, caller).expect("cancel");
        assert_eq!(
            registry.decline(cancelling.id, callee),
            Err(CallError::NotFound)
        );
    }

    #[test]
    fn expire_removes_only_ringing_calls() {
        let registry = CallRegistry::new();
        let (caller, callee, _) = users();
        let call = registry.create(caller, callee, false).expect("create");
        assert_eq!(registry.expire_if_ringing(Uuid::now_v7()), None);
        let expired = registry.expire_if_ringing(call.id).expect("expire");
        assert_eq!(expired.id, call.id);
        assert!(registry.get(call.id).is_none());
        assert!(registry.expire_if_ringing(call.id).is_none());
        assert!(registry.active_call_for(caller).is_none());
        assert!(registry.active_call_for(callee).is_none());
    }

    #[test]
    fn call_event_reasons_serialize_lowercase() {
        use vimto_common::CallEndReason;
        assert_eq!(
            serde_json::to_string(&CallEndReason::Declined).unwrap(),
            "\"declined\""
        );
        assert_eq!(
            serde_json::to_string(&CallEndReason::Cancelled).unwrap(),
            "\"cancelled\""
        );
        assert_eq!(
            serde_json::to_string(&CallEndReason::Timeout).unwrap(),
            "\"timeout\""
        );
        assert_eq!(
            serde_json::to_string(&CallEndReason::Ended).unwrap(),
            "\"ended\""
        );
    }
}
