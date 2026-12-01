use serde::{ser::SerializeMap, Deserialize, Serialize, Serializer};

use crate::types::{Chat, User};

/// Represents either [`User`] or anonymous user ([`Chat`]) that acts on behalf
/// of the chat
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(untagged)]
pub enum MaybeAnonymousUser {
    Chat(Chat),
    User(User),
}

impl MaybeAnonymousUser {
    pub(super) fn from_wire(user: Option<User>, chat: Option<Chat>) -> Option<Self> {
        chat.map(Self::Chat).or_else(|| user.map(Self::User))
    }

    pub(super) fn serialize_wire<S: Serializer>(
        &self,
        chat_key: &'static str,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(1))?;
        match self {
            Self::User(user) => map.serialize_entry("user", user)?,
            Self::Chat(chat) => map.serialize_entry(chat_key, chat)?,
        }
        map.end()
    }

    pub fn is_user(&self) -> bool {
        self.user().is_some()
    }

    pub fn is_chat(&self) -> bool {
        self.chat().is_some()
    }

    #[must_use]
    pub fn chat(&self) -> Option<&Chat> {
        match self {
            Self::Chat(chat) => Some(chat),
            _ => None,
        }
    }

    #[must_use]
    pub fn user(&self) -> Option<&User> {
        match self {
            Self::User(user) => Some(user),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_de() {
        let json = r#"{
            "id": 42,
            "is_bot": false,
            "first_name": "blah"
        }"#;

        let user: MaybeAnonymousUser = serde_json::from_str(json).unwrap();

        assert!(user.user().is_some());
    }

    #[test]
    fn chat_de() {
        let json = r#"{
            "id": -1001160242915,
            "title": "a",
            "type": "group"
        }"#;

        let chat: MaybeAnonymousUser = serde_json::from_str(json).unwrap();

        assert!(chat.chat().is_some());
    }
}
