//! Web Push configuration and subscription wire types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Response body for `GET /v1/push/config`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushConfigResponse {
    pub enabled: bool,
    pub public_key: Option<String>,
}

/// Browser PushSubscription keys (`subscription.toJSON().keys`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushSubscriptionKeys {
    pub p256dh: String,
    pub auth: String,
}

/// Request body for `POST /v1/push/subscriptions`.
///
/// Unknown fields (such as top-level `expirationTime` from
/// `PushSubscription.toJSON()`) are ignored by serde.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushSubscriptionRequest {
    pub endpoint: String,
    pub keys: PushSubscriptionKeys,
}

/// Subscription identity returned inside `{ "subscription": ... }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushSubscriptionResponse {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
}

/// Response envelope for `POST /v1/push/subscriptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushSubscriptionEnvelope {
    pub subscription: PushSubscriptionResponse,
}

/// Request body for `DELETE /v1/push/subscriptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushUnsubscribeRequest {
    pub endpoint: String,
}
