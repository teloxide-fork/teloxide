use serde::{Deserialize, Serialize};

use crate::types::{True, UserId};

/// Full information about the bot itself, returned by
/// [`GetMe`](crate::payloads::GetMe).
///
/// Settings absent in older Bot API responses are treated as disabled.
///
/// [The official docs](https://core.telegram.org/bots/api#botfullinfo).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct BotFullInfo {
    /// Unique identifier of the bot.
    pub id: UserId,
    /// Always `true`.
    pub is_bot: True,
    /// First name of the bot.
    pub first_name: String,
    /// Primary username of the bot, if assigned.
    pub username: Option<String>,
    /// All active usernames of the bot, if nonempty.
    pub active_usernames: Option<Vec<String>>,
    /// Whether the bot can be added to groups.
    pub can_join_groups: bool,
    /// Whether privacy mode is disabled for the bot.
    pub can_read_all_group_messages: bool,
    /// Whether the bot supports guest queries from chats it is not a member of.
    #[serde(default)]
    #[cfg_attr(test, schemars(!default))]
    pub supports_guest_queries: bool,
    /// Whether the bot supports inline queries.
    pub supports_inline_queries: bool,
    /// Placeholder shown in the input field after the bot's username in inline
    /// mode, if not using the default.
    pub inline_query_placeholder: Option<String>,
    /// Whether the bot requests the user's location with every inline query.
    #[serde(default)]
    #[cfg_attr(test, schemars(!default))]
    pub needs_inline_query_location: bool,
    /// Whether the bot can be connected to a user account to manage it.
    #[serde(default)]
    #[cfg_attr(test, schemars(!default))]
    pub can_connect_to_business: bool,
    /// Whether the bot has a main Web App.
    pub has_main_web_app: bool,
    /// Whether forum topic mode is enabled in private chats with the bot.
    #[serde(default)]
    #[cfg_attr(test, schemars(!default))]
    pub has_topics_enabled: bool,
    /// Whether users can create and delete topics in private chats with the
    /// bot.
    #[serde(default)]
    #[cfg_attr(test, schemars(!default))]
    pub allows_users_to_create_topics: bool,
    /// Whether topics are shown in a sidebar in private chats with the bot.
    #[serde(default)]
    #[cfg_attr(test, schemars(!default))]
    pub has_topic_sidebar: bool,
    /// Whether the bot can create and control other bots.
    #[serde(default)]
    #[cfg_attr(test, schemars(!default))]
    pub can_manage_bots: bool,
    /// Whether the bot can be assigned to process join request queries.
    #[serde(default)]
    #[cfg_attr(test, schemars(!default))]
    pub supports_join_request_queries: bool,
}

/// Former name for the response to [`GetMe`](crate::payloads::GetMe).
pub type Me = BotFullInfo;

impl BotFullInfo {
    /// Returns the primary username, or the first active username if there is
    /// no primary one.
    #[must_use]
    pub fn username(&self) -> Option<&str> {
        self.username
            .as_deref()
            .or_else(|| self.active_usernames.as_ref()?.first().map(String::as_str))
    }

    /// Returns a username mention of this bot, if it has a username.
    #[must_use]
    pub fn mention(&self) -> Option<String> {
        Some(format!("@{}", self.username()?))
    }

    /// Returns a `t.me` link to this bot, if it has a username.
    #[must_use]
    pub fn tme_url(&self) -> Option<reqwest::Url> {
        format!("https://t.me/{}", self.username()?).parse().ok()
    }
}

/// How the bot receives callback queries from buttons in its own messages.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum CallbackQueryMode {
    /// Always use `message`, even if the message is inaccessible.
    #[default]
    Default,
    /// Use `inline_message_id` if the message is inaccessible. The `message`
    /// field can still contain an inaccessible message if it was just deleted.
    Auto,
    /// Always use `inline_message_id` instead of `message`.
    Inline,
}

#[cfg(test)]
mod tests {
    use serde_json::{from_value, json};

    use super::BotFullInfo;
    use crate::{
        payloads::{SetMySettings, SetMySettingsSetters},
        types::CallbackQueryMode,
    };

    #[test]
    fn legacy_and_modern_get_me_responses() {
        let legacy = json!({
            "id": 42, "is_bot": true, "first_name": "Example", "username": "ExampleBot",
            "can_join_groups": true, "can_read_all_group_messages": false,
            "supports_inline_queries": false, "has_main_web_app": false,
            "last_name": "ignored legacy User field"
        });
        let info: crate::types::Me = from_value(legacy.clone()).unwrap();
        assert_eq!(info.username(), Some("ExampleBot"));
        assert!(info.active_usernames.is_none());
        assert!(info.inline_query_placeholder.is_none());
        let mut modern = legacy;
        let object = modern.as_object_mut().unwrap();
        object.remove("last_name");
        for flag in [
            "can_connect_to_business",
            "supports_guest_queries",
            "needs_inline_query_location",
            "has_topics_enabled",
            "allows_users_to_create_topics",
            "has_topic_sidebar",
            "can_manage_bots",
            "supports_join_request_queries",
        ] {
            assert_eq!(serde_json::to_value(&info).unwrap()[flag], false, "{flag}");
            object.insert(flag.to_owned(), json!(true));
        }
        object.insert("active_usernames".to_owned(), json!(["ExampleBot", "OtherBot"]));
        object.insert("inline_query_placeholder".to_owned(), json!("Search…"));
        let modern_info: BotFullInfo = from_value(modern.clone()).unwrap();
        assert_eq!(serde_json::to_value(modern_info).unwrap(), modern);
    }

    #[test]
    fn falls_back_to_active_username_when_primary_username_is_missing() {
        let me: BotFullInfo = from_value(json!({
            "id": 42, "is_bot": true, "first_name": "Example",
            "active_usernames": ["examplebot"],
            "can_join_groups": true, "can_read_all_group_messages": false,
            "supports_guest_queries": false, "supports_inline_queries": true,
            "inline_query_placeholder": "Search", "needs_inline_query_location": false,
            "can_connect_to_business": false, "has_main_web_app": false,
            "has_topics_enabled": true, "allows_users_to_create_topics": false,
            "has_topic_sidebar": true, "can_manage_bots": false,
            "supports_join_request_queries": false,
        }))
        .unwrap();
        assert_eq!(me.username(), Some("examplebot"));
        assert_eq!(me.mention().as_deref(), Some("@examplebot"));
        assert_eq!(me.tme_url().unwrap().as_str(), "https://t.me/examplebot");
        assert!(me.has_topic_sidebar);
    }

    #[test]
    fn settings_serialize_only_explicit_values() {
        let settings = SetMySettings::new()
            .supports_inline_queries(false)
            .has_topic_sidebar(true)
            .callback_query_mode(CallbackQueryMode::Auto);
        assert_eq!(
            serde_json::to_value(settings).unwrap(),
            json!({
                "supports_inline_queries": false,
                "has_topic_sidebar": true,
                "callback_query_mode": "auto"
            })
        );
    }
}
