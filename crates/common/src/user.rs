//! Public user profile wire types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

/// Public representation of a user. Never contains credential material.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicUser {
    pub id: Uuid,
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Request body for `PATCH /v1/users/me`.
///
/// - Omitted fields are left unchanged.
/// - `avatar_url: null` and `bio: null` clear the stored value.
/// - `display_name` may not be cleared.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateMeRequest {
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub avatar_url: Option<Option<String>>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub bio: Option<Option<String>>,
}

/// Distinguishes a missing field (`None`) from an explicit `null`
/// (`Some(None)`) when deserializing a nullable optional field.
pub(crate) fn deserialize_double_option<'de, D, T>(
    deserializer: D,
) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn update_me_distinguishes_missing_from_null() {
        let request: UpdateMeRequest = serde_json::from_value(json!({})).expect("valid");
        assert_eq!(request.display_name, None);
        assert_eq!(request.avatar_url, None);
        assert_eq!(request.bio, None);

        let request: UpdateMeRequest =
            serde_json::from_value(json!({ "avatar_url": null, "bio": null })).expect("valid");
        assert_eq!(request.display_name, None);
        assert_eq!(request.avatar_url, Some(None));
        assert_eq!(request.bio, Some(None));

        let request: UpdateMeRequest = serde_json::from_value(json!({
            "display_name": "Ada",
            "avatar_url": "https://example.com/a.png",
            "bio": "hello"
        }))
        .expect("valid");
        assert_eq!(request.display_name.as_deref(), Some("Ada"));
        assert_eq!(
            request.avatar_url,
            Some(Some("https://example.com/a.png".to_owned()))
        );
        assert_eq!(request.bio, Some(Some("hello".to_owned())));
    }

    #[test]
    fn public_user_json_fields_are_snake_case_and_public_only() {
        let user = PublicUser {
            id: Uuid::nil(),
            username: "ada".to_owned(),
            display_name: "Ada".to_owned(),
            avatar_url: None,
            bio: None,
            created_at: DateTime::from_timestamp(0, 0).expect("valid timestamp"),
        };
        let value = serde_json::to_value(&user).expect("serializes");
        let mut keys: Vec<&str> = value
            .as_object()
            .expect("object")
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            vec![
                "avatar_url",
                "bio",
                "created_at",
                "display_name",
                "id",
                "username"
            ]
        );
    }
}
