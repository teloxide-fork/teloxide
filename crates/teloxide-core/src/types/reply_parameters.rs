use serde::{Deserialize, Serialize};

use crate::types::{ChecklistTaskId, MessageEntity, MessageId, Recipient, RichText};

/// Describes reply parameters for the message that is being sent.
#[serde_with::skip_serializing_none]
#[derive(Default, Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ReplyParameters {
    /// Identifier of the message that will be replied to in the current chat,
    /// or in the chat _chat\_id_ if it is specified. Exactly one of this field
    /// and [`ephemeral_message_id`](Self::ephemeral_message_id) is required by
    /// Telegram.
    // Issue https://github.com/teloxide/teloxide/issues/1135
    #[serde(default, with = "crate::types::option_msg_id_as_int")]
    #[cfg_attr(test, schemars(with = "Option<i32>"))]
    pub message_id: Option<MessageId>,
    /// Identifier of the ephemeral message that will be replied to. Exactly one
    /// of this field and [`message_id`](Self::message_id) is required by
    /// Telegram.
    #[serde(default, with = "crate::types::option_msg_id_as_int")]
    #[cfg_attr(test, schemars(with = "Option<i32>"))]
    pub ephemeral_message_id: Option<MessageId>,
    /// If the message to be replied to is from a different chat, unique
    /// identifier for the chat or username of the channel (in the format
    /// `@channelusername`). Not supported for messages sent on behalf of a
    /// business account.
    pub chat_id: Option<Recipient>,
    /// Pass _true_ if the message should be sent even if the specified message
    /// to be replied to is not found; can be used only for replies in the
    /// same chat and forum topic. Always `false` for replies in another chat or
    /// forum topic. Always `true` for messages sent on behalf of a business
    /// account.
    pub allow_sending_without_reply: Option<bool>,
    /// Quoted part of the message to be replied to; 0-1024 characters after
    /// entities parsing. The quote must be an exact substring of the message to
    /// be replied to, including _bold_, _italic_, _underline_, _strikethrough_,
    /// _spoiler_, and _custom_emoji_ entities. The message will fail to send if
    /// the quote isn't found in the original message.
    pub quote: Option<String>,
    /// Mode for parsing entities in the quote. See [formatting options] for
    /// more details.
    ///
    /// [formatting options]: https://core.telegram.org/bots/api#formatting-options
    pub quote_parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the quote. It
    /// can be specified instead of quote_parse_mode.
    pub quote_entities: Option<Vec<MessageEntity>>,
    /// Quoted parts of a rich message, in their original order. The first and
    /// last parts may be partial; other parts must be quoted in full. Preserve
    /// the original formatting and nesting. Up to 32 parts with a total length
    /// of up to 1024 characters. When non-empty, this takes precedence over
    /// `quote`, `quote_parse_mode`, and `quote_entities`.
    pub quote_rich_texts: Option<Vec<RichText>>,
    /// Position of the quote in the original message in UTF-16 code units
    pub quote_position: Option<u32>,
    /// Identifier of the specific checklist task to be replied to
    pub checklist_task_id: Option<ChecklistTaskId>,
    /// Persistent identifier of the specific poll option to be replied to
    pub poll_option_id: Option<String>,
}

impl ReplyParameters {
    pub fn new(message_id: MessageId) -> Self {
        Self { message_id: Some(message_id), ..Self::default() }
    }

    pub fn new_ephemeral(ephemeral_message_id: MessageId) -> Self {
        Self { ephemeral_message_id: Some(ephemeral_message_id), ..Self::default() }
    }

    /// Setter for the `chat_id` field
    pub fn chat_id(mut self, chat_id: Recipient) -> Self {
        self.chat_id = Some(chat_id);
        self
    }

    /// Sets the `allow_sending_without_reply_field` to _true_
    pub fn allow_sending_without_reply(mut self) -> Self {
        self.allow_sending_without_reply = Some(true);
        self
    }

    /// Setter for the `quote` field
    pub fn quote(mut self, quote: String) -> Self {
        self.quote = Some(quote);
        self
    }

    /// Sets the quoted parts of a rich message.
    #[must_use]
    pub fn quote_rich_texts(mut self, texts: impl IntoIterator<Item = RichText>) -> Self {
        self.quote_rich_texts = Some(texts.into_iter().collect());
        self
    }

    /// Setter for the `checklist_task_id` field
    pub fn checklist_task_id(mut self, checklist_task_id: ChecklistTaskId) -> Self {
        self.checklist_task_id = Some(checklist_task_id);
        self
    }

    /// Setter for the `poll_option_id` field
    pub fn poll_option_id(mut self, poll_option_id: String) -> Self {
        self.poll_option_id = Some(poll_option_id);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_ordinary_and_ephemeral_reply_identifiers() {
        let ordinary = ReplyParameters::new(MessageId(42));
        let ordinary_json = serde_json::to_value(&ordinary).unwrap();
        assert_eq!(ordinary_json["message_id"], 42);
        assert_eq!(serde_json::from_value::<ReplyParameters>(ordinary_json).unwrap(), ordinary);

        let ephemeral = ReplyParameters::new_ephemeral(MessageId(7));
        let ephemeral_json = serde_json::to_value(&ephemeral).unwrap();
        assert_eq!(ephemeral_json["ephemeral_message_id"], 7);
        assert_eq!(serde_json::from_value::<ReplyParameters>(ephemeral_json).unwrap(), ephemeral);

        // A JSON object with only `message_id` (missing `ephemeral_message_id`)
        // must still deserialize, with `ephemeral_message_id` defaulting to `None`.
        let partial: ReplyParameters = serde_json::from_value(serde_json::json!({
            "message_id": 42
        }))
        .unwrap();
        assert_eq!(partial.message_id, Some(MessageId(42)));
        assert_eq!(partial.ephemeral_message_id, None);
    }
}
