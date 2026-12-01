use serde::{Deserialize, Serialize};

use crate::types::{
    Animation, Audio, Chat, Checklist, Contact, Dice, Document, Game, Giveaway, GiveawayWinners,
    Invoice, LinkPreviewOptions, LivePhoto, Location, MessageId, MessageOrigin, PaidMediaInfo,
    PhotoSize, Poll, Sticker, Story, Venue, Video, VideoNote, Voice, Widget,
};

/// This object contains information about a message that is being replied to,
/// which may come from another chat or forum topic.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ExternalReplyInfo {
    /// Origin of the message replied to by the given message.
    pub origin: MessageOrigin,
    /// Chat the original message belongs to. Available only if the chat is a
    /// supergroup or a channel.
    pub chat: Option<Chat>,
    /// Unique message identifier inside the original chat. Available only if
    /// the original chat is a supergroup or a channel.
    #[serde(default, with = "crate::types::option_msg_id_as_int")]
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

#[derive(Deserialize)]
struct ExternalReplyInfoHeader {
    origin: MessageOrigin,
    chat: Option<Chat>,
    #[serde(default, with = "crate::types::option_msg_id_as_int")]
    message_id: Option<MessageId>,
    link_preview_options: Option<LinkPreviewOptions>,
    #[serde(default)]
    has_media_spoiler: bool,
}

fn take_non_null(
    map: &mut serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Option<serde_json::Value> {
    map.remove(key).filter(|val| !val.is_null())
}

fn parse_variant<T, F>(
    val: serde_json::Value,
    wrap: F,
) -> Result<ExternalReplyInfoKind, serde_json::Error>
where
    T: serde::de::DeserializeOwned,
    F: FnOnce(T) -> ExternalReplyInfoKind,
{
    T::deserialize(val).map(wrap)
}

impl<'de> Deserialize<'de> for ExternalReplyInfo {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let mut map = serde_json::Map::<String, serde_json::Value>::deserialize(deserializer)?;

        // Probe and extract only the highest-precedence content key first so a
        // malformed or changed lower-precedence compatibility field cannot break
        // decoding of the primary media variant (`Animation` > `Document`,
        // `Venue` > `Location`, `LivePhoto` > `Photo`).
        let kind = if let Some(v) = take_non_null(&mut map, "animation") {
            Some(parse_variant(v, ExternalReplyInfoKind::Animation))
        } else if let Some(v) = take_non_null(&mut map, "audio") {
            Some(parse_variant(v, ExternalReplyInfoKind::Audio))
        } else if let Some(v) = take_non_null(&mut map, "contact") {
            Some(parse_variant(v, ExternalReplyInfoKind::Contact))
        } else if let Some(v) = take_non_null(&mut map, "dice") {
            Some(parse_variant(v, ExternalReplyInfoKind::Dice))
        } else if let Some(v) = take_non_null(&mut map, "paid_media") {
            Some(parse_variant(v, ExternalReplyInfoKind::PaidMedia))
        } else if let Some(v) = take_non_null(&mut map, "game") {
            Some(parse_variant(v, ExternalReplyInfoKind::Game))
        } else if let Some(v) = take_non_null(&mut map, "venue") {
            Some(parse_variant(v, ExternalReplyInfoKind::Venue))
        } else if let Some(v) = take_non_null(&mut map, "location") {
            Some(parse_variant(v, ExternalReplyInfoKind::Location))
        } else if let Some(v) = take_non_null(&mut map, "live_photo") {
            Some(LivePhoto::deserialize(v).map(|mut lp| {
                if lp.photo.is_none() {
                    if let Some(photo_val) = take_non_null(&mut map, "photo") {
                        if let Ok(photo) = Vec::<PhotoSize>::deserialize(photo_val) {
                            lp.photo = Some(photo);
                        }
                    }
                }
                ExternalReplyInfoKind::LivePhoto(lp)
            }))
        } else if let Some(v) = take_non_null(&mut map, "photo") {
            Some(parse_variant(v, ExternalReplyInfoKind::Photo))
        } else if let Some(v) = take_non_null(&mut map, "document") {
            Some(parse_variant(v, ExternalReplyInfoKind::Document))
        } else if let Some(v) = take_non_null(&mut map, "poll") {
            Some(parse_variant(v, ExternalReplyInfoKind::Poll))
        } else if let Some(v) = take_non_null(&mut map, "checklist") {
            Some(parse_variant(v, ExternalReplyInfoKind::Checklist))
        } else if let Some(v) = take_non_null(&mut map, "sticker") {
            Some(parse_variant(v, ExternalReplyInfoKind::Sticker))
        } else if let Some(v) = take_non_null(&mut map, "story") {
            Some(parse_variant(v, ExternalReplyInfoKind::Story))
        } else if let Some(v) = take_non_null(&mut map, "giveaway") {
            Some(parse_variant(v, ExternalReplyInfoKind::Giveaway))
        } else if let Some(v) = take_non_null(&mut map, "giveaway_winners") {
            Some(parse_variant(v, ExternalReplyInfoKind::GiveawayWinners))
        } else if let Some(v) = take_non_null(&mut map, "video") {
            Some(parse_variant(v, ExternalReplyInfoKind::Video))
        } else if let Some(v) = take_non_null(&mut map, "video_note") {
            Some(parse_variant(v, ExternalReplyInfoKind::VideoNote))
        } else if let Some(v) = take_non_null(&mut map, "voice") {
            Some(parse_variant(v, ExternalReplyInfoKind::Voice))
        } else if let Some(v) = take_non_null(&mut map, "invoice") {
            Some(parse_variant(v, ExternalReplyInfoKind::Invoice))
        } else {
            take_non_null(&mut map, "widget")
                .map(|v| parse_variant(v, ExternalReplyInfoKind::Widget))
        }
        .transpose()
        .map_err(serde::de::Error::custom)?;

        let header = ExternalReplyInfoHeader::deserialize(serde_json::Value::Object(map))
            .map_err(serde::de::Error::custom)?;

        Ok(Self {
            origin: header.origin,
            chat: header.chat,
            message_id: header.message_id,
            link_preview_options: header.link_preview_options,
            has_media_spoiler: header.has_media_spoiler,
            kind,
        })
    }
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

    #[test]
    fn prefers_live_photo_and_preserves_widget_content() {
        let photo = format!(
            r#"{{{CHANNEL_ORIGIN},"live_photo":{{"file_id":"live","file_unique_id":"unique","width":1,"height":1,"duration":1}},"photo":[{{"file_id":"photo","file_unique_id":"unique","width":1,"height":1}}]}}"#
        );
        let reply: ExternalReplyInfo = serde_json::from_str(&photo).unwrap();
        assert!(
            matches!(reply.kind, Some(ExternalReplyInfoKind::LivePhoto(p)) if p.photo.as_ref().is_some_and(|photos| photos.len() == 1))
        );

        let widget = r#"{"origin":{"type":"user","date":0,"sender_user":{"id":1,"is_bot":false,"first_name":"Sender"}},"widget":{"html":"example"}}"#;
        let reply: ExternalReplyInfo = serde_json::from_str(widget).unwrap();
        assert_eq!(reply.message_id, None);
        assert!(
            matches!(reply.kind, Some(ExternalReplyInfoKind::Widget(ref w)) if w.html == "example")
        );
        assert_eq!(
            serde_json::from_value::<ExternalReplyInfo>(serde_json::to_value(&reply).unwrap())
                .unwrap(),
            reply
        );
    }
}
