use serde::{Deserialize, Serialize};

use crate::types::{
    Animation, Audio, Chat, Checklist, Contact, Dice, Document, Game, Giveaway, GiveawayWinners,
    Invoice, LinkPreviewOptions, LivePhoto, Location, MessageId, MessageOrigin, PaidMediaInfo,
    PhotoSize, Poll, Sticker, Story, Venue, Video, VideoNote, Voice, Widget,
};

/// This object contains information about a message that is being replied to,
/// which may come from another chat or forum topic.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ExternalReplyInfo {
    /// Origin of the message replied to by the given message.
    pub origin: MessageOrigin,
    /// Chat the original message belongs to. Available only if the chat is a
    /// supergroup or a channel.
    pub chat: Option<Chat>,
    /// Unique message identifier inside the original chat. Available only if
    /// the original chat is a supergroup or a channel.
    #[serde(with = "crate::types::option_msg_id_as_int")]
    #[cfg_attr(test, schemars(with = "Option<i32>"))]
    pub message_id: Option<MessageId>,
    /// Options used for link preview generation for the original message, if it
    /// is a text message.
    pub link_preview_options: Option<LinkPreviewOptions>,
    /// _true_, if the message media is covered by a spoiler animation.
    #[serde(default)]
    pub has_media_spoiler: bool,

    /// Media (or other content) of the original message. `None` if the
    /// original message has no media, e.g. it is a plain text message.
    #[serde(flatten)]
    pub kind: Option<ExternalReplyInfoKind>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum ExternalReplyInfoKind {
    // Note:
    // - `Venue` must be in front of `Location`
    // - `Animation` must be in front of `Document`
    //
    // This is needed so serde doesn't parse `Venue` as `Location` or `Animation` as `Document`
    // (for backward compatability telegram duplicates some fields).
    //
    // See <https://github.com/teloxide/teloxide/issues/481>
    Animation(Animation),
    Audio(Audio),
    Contact(Contact),
    Dice(Dice),
    Document(Document),
    PaidMedia(PaidMediaInfo),
    Game(Game),
    Venue(Venue),
    Location(Location),
    Photo(Vec<PhotoSize>),
    Poll(Poll),
    Checklist(Checklist),
    Sticker(Sticker),
    Story(Story),
    Giveaway(Giveaway),
    GiveawayWinners(GiveawayWinners),
    LivePhoto(LivePhoto),
    Video(Video),
    VideoNote(VideoNote),
    Voice(Voice),
    Invoice(Invoice),
    Widget(Widget),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserialize_live_photo() {
        let reply: ExternalReplyInfo = serde_json::from_str(
            r#"{
                "origin":{
                    "type":"user",
                    "date":0,
                    "sender_user":{"id":1,"is_bot":false,"first_name":"Sender"}
                },
                "message_id":1,
                "live_photo":{
                    "file_id":"live-photo",
                    "file_unique_id":"unique-live-photo",
                    "width":320,
                    "height":240,
                    "duration":3
                }
            }"#,
        )
        .unwrap();

        assert!(matches!(reply.kind, Some(ExternalReplyInfoKind::LivePhoto(_))));
    }

    const CHANNEL_ORIGIN: &str = r#""origin":{
        "type":"channel",
        "chat":{"id":-1001234567890,"title":"Chan","type":"channel"},
        "message_id":5,
        "date":1721162577
    },
    "chat":{"id":-1001234567890,"title":"Chan","type":"channel"},
    "message_id":5"#;

    #[test]
    fn deserialize_without_media() {
        let json = format!("{{{CHANNEL_ORIGIN}}}");
        let reply: ExternalReplyInfo = serde_json::from_str(&json).unwrap();

        assert_eq!(reply.kind, None);
        assert_eq!(reply.message_id, Some(MessageId(5)));
        assert!(reply.chat.is_some());
        assert!(matches!(reply.origin, MessageOrigin::Channel { .. }));
    }

    #[test]
    fn deserialize_with_photo() {
        let json = format!(
            r#"{{{CHANNEL_ORIGIN},"photo":[{{"file_id":"a","file_unique_id":"b","width":1,"height":1,"file_size":1}}]}}"#
        );
        let reply: ExternalReplyInfo = serde_json::from_str(&json).unwrap();

        assert!(matches!(reply.kind, Some(ExternalReplyInfoKind::Photo(ref p)) if p.len() == 1));
    }

    #[test]
    fn serialize_round_trip() {
        let json = format!("{{{CHANNEL_ORIGIN}}}");
        let reply: ExternalReplyInfo = serde_json::from_str(&json).unwrap();

        let value = serde_json::to_value(&reply).unwrap();
        let obj = value.as_object().unwrap();
        assert!(!obj.contains_key("photo"));
        assert!(!obj.contains_key("kind"));
        assert_eq!(serde_json::from_value::<ExternalReplyInfo>(value).unwrap(), reply);

        let json = format!(
            r#"{{{CHANNEL_ORIGIN},"photo":[{{"file_id":"a","file_unique_id":"b","width":1,"height":1,"file_size":1}}]}}"#
        );
        let reply: ExternalReplyInfo = serde_json::from_str(&json).unwrap();
        let value = serde_json::to_value(&reply).unwrap();
        assert!(value.get("photo").is_some());
        assert_eq!(serde_json::from_value::<ExternalReplyInfo>(value).unwrap(), reply);
    }
}
