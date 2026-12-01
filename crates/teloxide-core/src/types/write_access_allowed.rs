use serde::{Deserialize, Serialize};

use crate::types::User;

/// This object represents a service message about a user allowing a bot to
/// write messages after adding the bot to the attachment menu or launching a
/// Web App from a link, or after being invited by the bot owner.
///
/// [The official docs](https://core.telegram.org/bots/api#writeaccessallowed).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WriteAccessAllowed {
    /// Name of the Web App which was launched from a link
    pub web_app_name: Option<String>,
    /// `true`, if the access was granted after the user accepted an explicit
    /// request from a Web App sent by the method [requestWriteAccess](https://core.telegram.org/bots/webapps#initializing-mini-apps)
    pub from_request: Option<bool>,
    /// `true`, if the access was granted when the bot was added to the
    /// attachment or side menu
    pub from_attachment_menu: Option<bool>,
    /// The bot owner, if they invited the user via a `https://t.me/botinvite/<bot_username>` link.
    pub inviter: Option<User>,
}

#[cfg(test)]
mod tests {
    use crate::types::{Message, UserId};

    #[test]
    fn bot_owner_invitation_is_a_mentioned_user() {
        let message: Message = serde_json::from_str(
            r#"{
            "message_id": 1, "date": 0,
            "chat": {"id": 1, "type": "private"},
            "write_access_allowed": {"inviter": {"id": 2, "is_bot": false, "first_name": "Owner"}}
        }"#,
        )
        .unwrap();
        assert_eq!(message.mentioned_users().map(|user| user.id).collect::<Vec<_>>(), [UserId(2)]);
    }
}
