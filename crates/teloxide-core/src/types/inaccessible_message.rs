use serde::{Deserialize, Serialize};

use crate::types::{Chat, MessageId};

/// This object describes a message that was deleted or is otherwise
/// inaccessible to the bot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Wire", into = "Wire")]
#[cfg_attr(test, derive(schemars::JsonSchema), schemars(with = "Wire"))]
pub struct InaccessibleMessage {
    /// Chat the message belonged to
    pub chat: Chat,
    /// Unique message identifier inside the chat
    pub message_id: MessageId,
}

#[derive(Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
struct Wire {
    chat: Chat,
    #[serde(flatten)]
    message_id: MessageId,
    date: i64,
}

impl From<InaccessibleMessage> for Wire {
    fn from(message: InaccessibleMessage) -> Self {
        Self { chat: message.chat, message_id: message.message_id, date: 0 }
    }
}

impl TryFrom<Wire> for InaccessibleMessage {
    type Error = &'static str;

    fn try_from(wire: Wire) -> Result<Self, Self::Error> {
        if wire.date != 0 {
            return Err("inaccessible messages must have date 0");
        }
        Ok(Self { chat: wire.chat, message_id: wire.message_id })
    }
}
