use serde::{Deserialize, Deserializer, Serialize};

use crate::types::{InputFile, InputFileLike, MessageEntity, ParseMode, Seconds};

// Only references can be reconstructed from JSON; multipart content is absent.
fn file_reference<E: serde::de::Error>(file: String) -> Result<InputFile, E> {
    if file.starts_with("attach://") {
        return Err(E::custom("cannot deserialize a multipart attachment without its file data"));
    }
    if file.starts_with("http://") || file.starts_with("https://") {
        return url::Url::parse(&file).map(InputFile::url).map_err(E::custom);
    }
    Ok(InputFile::file_id(crate::types::FileId(file)))
}

fn deserialize_file_reference<'de, D: Deserializer<'de>>(d: D) -> Result<InputFile, D::Error> {
    file_reference(String::deserialize(d)?)
}

fn deserialize_optional_file_reference<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<InputFile>, D::Error> {
    Option::<String>::deserialize(d)?.map(file_reference).transpose()
}

/// This object represents the content of a media message to be sent.
///
/// [The official docs](https://core.telegram.org/bots/api#inputmedia).
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum InputMedia {
    Photo(InputMediaPhoto),
    Video(InputMediaVideo),
    Animation(InputMediaAnimation),
    Audio(InputMediaAudio),
    Document(InputMediaDocument),
    LivePhoto(InputMediaLivePhoto),
    VoiceNote(InputMediaVoiceNote),
}

/// Media that can be embedded in an
/// [`InputRichMessageMedia`](crate::types::InputRichMessageMedia).
///
/// Unlike [`InputMedia`], this union intentionally excludes live photos because
/// the Bot API does not allow them in rich messages.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(inline))]
#[cfg_attr(test, schemars(!tag, untagged))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InputRichMedia {
    Animation(InputMediaAnimation),
    Audio(InputMediaAudio),
    Document(InputMediaDocument),
    Photo(InputMediaPhoto),
    Video(InputMediaVideo),
    VoiceNote(InputMediaVoiceNote),
}

/// Media that can be sent as a part of a media group (album) via
/// [`SendMediaGroup`](crate::payloads::SendMediaGroup).
///
/// Unlike [`InputMedia`], this union intentionally excludes animations and
/// voice notes because the Bot API does not allow them in media groups.
///
/// Use `InputGroupMedia::from(..)`/`.into()` on a concrete `InputMedia*` type,
/// or `TryFrom<InputMedia>` for converting from an [`InputMedia`].
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(inline))]
#[cfg_attr(test, schemars(!tag, untagged))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InputGroupMedia {
    Audio(InputMediaAudio),
    Document(InputMediaDocument),
    LivePhoto(InputMediaLivePhoto),
    Photo(InputMediaPhoto),
    Video(InputMediaVideo),
}

/// Error returned when an [`InputMedia`] can't be used in a media group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsupportedGroupMedia {
    /// The `type` of the unsupported media.
    pub kind: &'static str,
}

impl std::fmt::Display for UnsupportedGroupMedia {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "`{}` media can't be sent in a media group", self.kind)
    }
}

impl std::error::Error for UnsupportedGroupMedia {}

macro_rules! group_media_from {
    ($($variant:ident($ty:ident)),* $(,)?) => {$(
        impl From<$ty> for InputGroupMedia {
            fn from(media: $ty) -> Self {
                Self::$variant(media)
            }
        }
    )*};
}

group_media_from! {
    Audio(InputMediaAudio),
    Document(InputMediaDocument),
    LivePhoto(InputMediaLivePhoto),
    Photo(InputMediaPhoto),
    Video(InputMediaVideo),
}

impl TryFrom<InputMedia> for InputGroupMedia {
    type Error = UnsupportedGroupMedia;

    fn try_from(media: InputMedia) -> Result<Self, Self::Error> {
        match media {
            InputMedia::Audio(m) => Ok(Self::Audio(m)),
            InputMedia::Document(m) => Ok(Self::Document(m)),
            InputMedia::LivePhoto(m) => Ok(Self::LivePhoto(m)),
            InputMedia::Photo(m) => Ok(Self::Photo(m)),
            InputMedia::Video(m) => Ok(Self::Video(m)),
            InputMedia::Animation(_) => Err(UnsupportedGroupMedia { kind: "animation" }),
            InputMedia::VoiceNote(_) => Err(UnsupportedGroupMedia { kind: "voice_note" }),
        }
    }
}

impl From<InputGroupMedia> for InputMedia {
    fn from(media: InputGroupMedia) -> Self {
        match media {
            InputGroupMedia::Audio(m) => Self::Audio(m),
            InputGroupMedia::Document(m) => Self::Document(m),
            InputGroupMedia::LivePhoto(m) => Self::LivePhoto(m),
            InputGroupMedia::Photo(m) => Self::Photo(m),
            InputGroupMedia::Video(m) => Self::Video(m),
        }
    }
}

impl InputGroupMedia {
    /// Returns an iterator of all files in this input media
    pub(crate) fn files(&self) -> impl Iterator<Item = &InputFile> {
        use InputGroupMedia::*;

        let files = match self {
            Photo(InputMediaPhoto { media, .. }) => [Some(media), None, None],
            Document(InputMediaDocument { media, thumbnail, .. })
            | Audio(InputMediaAudio { media, thumbnail, .. }) => {
                [Some(media), thumbnail.as_ref(), None]
            }
            Video(InputMediaVideo { media, thumbnail, cover, .. }) => {
                [Some(media), thumbnail.as_ref(), cover.as_ref()]
            }
            LivePhoto(InputMediaLivePhoto { media, photo, .. }) => [Some(media), Some(photo), None],
        };

        files.into_iter().flatten()
    }

    /// Returns an iterator of all files in this input media
    pub(crate) fn files_mut(&mut self) -> impl Iterator<Item = &mut InputFile> {
        use InputGroupMedia::*;

        let files = match self {
            Photo(InputMediaPhoto { media, .. }) => [Some(media), None, None],
            Document(InputMediaDocument { media, thumbnail, .. })
            | Audio(InputMediaAudio { media, thumbnail, .. }) => {
                [Some(media), thumbnail.as_mut(), None]
            }
            Video(InputMediaVideo { media, thumbnail, cover, .. }) => {
                [Some(media), thumbnail.as_mut(), cover.as_mut()]
            }
            LivePhoto(InputMediaLivePhoto { media, photo, .. }) => [Some(media), Some(photo), None],
        };

        files.into_iter().flatten()
    }
}

impl InputFileLike for InputGroupMedia {
    fn copy_into(&self, into: &mut dyn FnMut(InputFile)) {
        self.files().for_each(|file| file.copy_into(into));
    }

    fn move_into(&mut self, into: &mut dyn FnMut(InputFile)) {
        self.files_mut().for_each(|file| file.move_into(into));
    }
}

/// Represents a photo to be sent.
///
/// [The official docs](https://core.telegram.org/bots/api#inputmediaphoto).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputMediaPhoto {
    /// File to send.
    #[serde(deserialize_with = "deserialize_file_reference")]
    pub media: InputFile,

    /// Caption of the photo to be sent, 0-1024 characters.
    pub caption: Option<String>,

    /// Send [Markdown] or [HTML], if you want Telegram apps to show [bold,
    /// italic, fixed-width text or inline URLs] in the media caption.
    ///
    /// [Markdown]: https://core.telegram.org/bots/api#markdown-style
    /// [HTML]: https://core.telegram.org/bots/api#html-style
    /// [bold, italic, fixed-width text or inline URLs]: https://core.telegram.org/bots/api#formatting-options
    pub parse_mode: Option<ParseMode>,

    /// List of special entities that appear in the caption, which can be
    /// specified instead of `parse_mode`.
    pub caption_entities: Option<Vec<MessageEntity>>,

    /// Pass `true`, if the caption must be shown above the message media.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub show_caption_above_media: bool,

    /// Pass `true` if the photo needs to be covered with a spoiler animation.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,
}

impl InputMediaPhoto {
    pub const fn new(media: InputFile) -> Self {
        Self {
            media,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: false,
            has_spoiler: false,
        }
    }

    pub fn media(mut self, val: InputFile) -> Self {
        self.media = val;
        self
    }

    pub fn caption<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.caption = Some(val.into());
        self
    }

    pub const fn parse_mode(mut self, val: ParseMode) -> Self {
        self.parse_mode = Some(val);
        self
    }

    pub fn caption_entities<C>(mut self, val: C) -> Self
    where
        C: IntoIterator<Item = MessageEntity>,
    {
        self.caption_entities = Some(val.into_iter().collect());
        self
    }

    pub fn show_caption_above_media(mut self, val: bool) -> Self {
        self.show_caption_above_media = val;
        self
    }

    /// Sets [`has_spoiler`] to `true`.
    ///
    /// [`has_spoiler`]: InputMediaPhoto::has_spoiler
    pub fn spoiler(mut self) -> Self {
        self.has_spoiler = true;
        self
    }
}

/// Represents a live photo to be sent.
///
/// [The official docs](https://core.telegram.org/bots/api#inputmedialivephoto).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputMediaLivePhoto {
    /// Live photo video to send.
    #[serde(deserialize_with = "deserialize_file_reference")]
    pub media: InputFile,

    /// Photo to send.
    #[serde(deserialize_with = "deserialize_file_reference")]
    pub photo: InputFile,

    /// Caption of the live photo to be sent, 0-1024 characters.
    pub caption: Option<String>,

    /// Send [Markdown] or [HTML], if you want Telegram apps to show [bold,
    /// italic, fixed-width text or inline URLs] in the media caption.
    ///
    /// [Markdown]: https://core.telegram.org/bots/api#markdown-style
    /// [HTML]: https://core.telegram.org/bots/api#html-style
    /// [bold, italic, fixed-width text or inline URLs]: https://core.telegram.org/bots/api#formatting-options
    pub parse_mode: Option<ParseMode>,

    /// List of special entities that appear in the caption, which can be
    /// specified instead of `parse_mode`.
    pub caption_entities: Option<Vec<MessageEntity>>,

    /// Pass `true`, if the caption must be shown above the message media.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub show_caption_above_media: bool,

    /// Pass `true` if the live photo needs to be covered with a spoiler
    /// animation.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,
}

impl InputMediaLivePhoto {
    pub const fn new(media: InputFile, photo: InputFile) -> Self {
        Self {
            media,
            photo,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: false,
            has_spoiler: false,
        }
    }

    pub fn media(mut self, val: InputFile) -> Self {
        self.media = val;
        self
    }

    pub fn photo(mut self, val: InputFile) -> Self {
        self.photo = val;
        self
    }

    pub fn caption<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.caption = Some(val.into());
        self
    }

    pub const fn parse_mode(mut self, val: ParseMode) -> Self {
        self.parse_mode = Some(val);
        self
    }

    pub fn caption_entities<C>(mut self, val: C) -> Self
    where
        C: IntoIterator<Item = MessageEntity>,
    {
        self.caption_entities = Some(val.into_iter().collect());
        self
    }

    pub fn show_caption_above_media(mut self, val: bool) -> Self {
        self.show_caption_above_media = val;
        self
    }

    /// Sets [`has_spoiler`] to `true`.
    ///
    /// [`has_spoiler`]: InputMediaLivePhoto::has_spoiler
    pub fn spoiler(mut self) -> Self {
        self.has_spoiler = true;
        self
    }
}

/// Represents a video to be sent.
///
/// [The official docs](https://core.telegram.org/bots/api#inputmediavideo).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputMediaVideo {
    // File to send.
    #[serde(deserialize_with = "deserialize_file_reference")]
    pub media: InputFile,

    /// Thumbnail of the file sent; can be ignored if thumbnail generation
    /// for the file is supported server-side. The thumbnail should be in
    /// JPEG format and less than 200 kB in size. A thumbnail‘s width and
    /// height should not exceed 320. Ignored if the file is not uploaded
    /// using multipart/form-data.
    #[serde(default, deserialize_with = "deserialize_optional_file_reference")]
    pub thumbnail: Option<InputFile>,

    /// Cover for the video in the message. Pass a file_id to send a file that
    /// exists on the Telegram servers (recommended), pass an HTTP URL for
    /// Telegram to get a file from the Internet, or pass
    /// “attach://<file_attach_name>” to upload a new one using
    /// multipart/form-data under <file_attach_name> name
    #[serde(default, deserialize_with = "deserialize_optional_file_reference")]
    pub cover: Option<InputFile>,

    /// Start timestamp for the video in the message
    pub start_timestamp: Option<Seconds>,

    /// Caption of the video to be sent, 0-1024 characters.
    pub caption: Option<String>,

    /// Send [Markdown] or [HTML], if you want Telegram apps to show [bold,
    /// italic, fixed-width text or inline URLs] in the media caption.
    ///
    /// [Markdown]: https://core.telegram.org/bots/api#markdown-style
    /// [HTML]: https://core.telegram.org/bots/api#html-style
    /// [bold, italic, fixed-width text or inline URLs]: https://core.telegram.org/bots/api#formatting-options
    pub parse_mode: Option<ParseMode>,

    /// List of special entities that appear in the caption, which can be
    /// specified instead of `parse_mode`.
    pub caption_entities: Option<Vec<MessageEntity>>,

    /// Pass `true`, if the caption must be shown above the message media.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub show_caption_above_media: bool,

    /// Video width.
    pub width: Option<u16>,

    /// Video height.
    pub height: Option<u16>,

    /// Video duration.
    pub duration: Option<u16>,

    /// Pass `true`, if the uploaded video is suitable for streaming.
    pub supports_streaming: Option<bool>,

    /// Pass `true` if the video needs to be covered with a spoiler animation.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,
}

impl InputMediaVideo {
    pub const fn new(media: InputFile) -> Self {
        Self {
            media,
            thumbnail: None,
            caption: None,
            cover: None,
            start_timestamp: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: false,
            width: None,
            height: None,
            duration: None,
            supports_streaming: None,
            has_spoiler: false,
        }
    }

    pub fn media(mut self, val: InputFile) -> Self {
        self.media = val;
        self
    }

    pub fn thumbnail(mut self, val: InputFile) -> Self {
        self.thumbnail = Some(val);
        self
    }

    pub fn caption<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.caption = Some(val.into());
        self
    }

    pub fn cover(mut self, val: InputFile) -> Self {
        self.cover = Some(val);
        self
    }

    pub fn start_timestamp(mut self, val: Seconds) -> Self {
        self.start_timestamp = Some(val);
        self
    }

    pub const fn parse_mode(mut self, val: ParseMode) -> Self {
        self.parse_mode = Some(val);
        self
    }

    pub fn caption_entities<C>(mut self, val: C) -> Self
    where
        C: IntoIterator<Item = MessageEntity>,
    {
        self.caption_entities = Some(val.into_iter().collect());
        self
    }

    pub fn show_caption_above_media(mut self, val: bool) -> Self {
        self.show_caption_above_media = val;
        self
    }

    pub const fn width(mut self, val: u16) -> Self {
        self.width = Some(val);
        self
    }

    pub const fn height(mut self, val: u16) -> Self {
        self.height = Some(val);
        self
    }

    pub const fn duration(mut self, val: u16) -> Self {
        self.duration = Some(val);
        self
    }

    pub const fn supports_streaming(mut self, val: bool) -> Self {
        self.supports_streaming = Some(val);
        self
    }

    /// Sets [`has_spoiler`] to `true`.
    ///
    /// [`has_spoiler`]: InputMediaVideo::has_spoiler
    pub fn spoiler(mut self) -> Self {
        self.has_spoiler = true;
        self
    }
}

/// Represents an animation file (GIF or H.264/MPEG-4 AVC video without
/// sound) to be sent.
///
/// [The official docs](https://core.telegram.org/bots/api#inputmediaanimation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputMediaAnimation {
    /// File to send.
    #[serde(deserialize_with = "deserialize_file_reference")]
    pub media: InputFile,

    /// Thumbnail of the file sent; can be ignored if thumbnail generation
    /// for the file is supported server-side. The thumbnail should be in
    /// JPEG format and less than 200 kB in size. A thumbnail‘s width and
    /// height should not exceed 320. Ignored if the file is not uploaded
    /// using multipart/form-data.
    #[serde(default, deserialize_with = "deserialize_optional_file_reference")]
    pub thumbnail: Option<InputFile>,

    /// Caption of the animation to be sent, 0-1024 characters.
    pub caption: Option<String>,

    /// Send [Markdown] or [HTML], if you want Telegram apps to show [bold,
    /// italic, fixed-width text or inline URLs] in the media caption.
    ///
    /// [Markdown]: https://core.telegram.org/bots/api#markdown-style
    /// [HTML]: https://core.telegram.org/bots/api#html-style
    /// [bold, italic, fixed-width text or inline URLs]: https://core.telegram.org/bots/api#formatting-options
    pub parse_mode: Option<ParseMode>,

    /// List of special entities that appear in the caption, which can be
    /// specified instead of `parse_mode`.
    pub caption_entities: Option<Vec<MessageEntity>>,

    /// Pass `true`, if the caption must be shown above the message media.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub show_caption_above_media: bool,

    /// Animation width.
    pub width: Option<u16>,

    /// Animation height.
    pub height: Option<u16>,

    /// Animation duration.
    pub duration: Option<u16>,

    /// Pass `true` if the animation needs to be covered with a spoiler
    /// animation.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,
}

impl InputMediaAnimation {
    pub const fn new(media: InputFile) -> Self {
        Self {
            media,
            thumbnail: None,
            caption: None,
            parse_mode: None,
            width: None,
            height: None,
            duration: None,
            caption_entities: None,
            show_caption_above_media: false,
            has_spoiler: false,
        }
    }

    pub fn media(mut self, val: InputFile) -> Self {
        self.media = val;
        self
    }

    pub fn thumbnail(mut self, val: InputFile) -> Self {
        self.thumbnail = Some(val);
        self
    }

    pub fn caption<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.caption = Some(val.into());
        self
    }

    pub const fn parse_mode(mut self, val: ParseMode) -> Self {
        self.parse_mode = Some(val);
        self
    }

    pub fn caption_entities<C>(mut self, val: C) -> Self
    where
        C: IntoIterator<Item = MessageEntity>,
    {
        self.caption_entities = Some(val.into_iter().collect());
        self
    }

    pub fn show_caption_above_media(mut self, val: bool) -> Self {
        self.show_caption_above_media = val;
        self
    }

    pub const fn width(mut self, val: u16) -> Self {
        self.width = Some(val);
        self
    }

    pub const fn height(mut self, val: u16) -> Self {
        self.height = Some(val);
        self
    }

    pub const fn duration(mut self, val: u16) -> Self {
        self.duration = Some(val);
        self
    }

    /// Sets [`has_spoiler`] to `true`.
    ///
    /// [`has_spoiler`]: InputMediaAnimation::has_spoiler
    pub fn spoiler(mut self) -> Self {
        self.has_spoiler = true;
        self
    }
}

/// Represents an audio file to be treated as music to be sent.
///
/// [The official docs](https://core.telegram.org/bots/api#inputmediaaudio).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputMediaAudio {
    /// File to send.
    pub media: InputFile,

    /// Thumbnail of the file sent; can be ignored if thumbnail generation
    /// for the file is supported server-side. The thumbnail should be in
    /// JPEG format and less than 200 kB in size. A thumbnail‘s width and
    /// height should not exceed 320. Ignored if the file is not uploaded
    /// using multipart/form-data.
    pub thumbnail: Option<InputFile>,

    /// Caption of the audio to be sent, 0-1024 characters.
    pub caption: Option<String>,

    /// Send [Markdown] or [HTML], if you want Telegram apps to show [bold,
    /// italic, fixed-width text or inline URLs] in the media caption.
    ///
    /// [Markdown]: https://core.telegram.org/bots/api#markdown-style
    /// [HTML]: https://core.telegram.org/bots/api#html-style
    /// [bold, italic, fixed-width text or inline URLs]: https://core.telegram.org/bots/api#formatting-options
    pub parse_mode: Option<ParseMode>,

    /// List of special entities that appear in the caption, which can be
    /// specified instead of `parse_mode`.
    pub caption_entities: Option<Vec<MessageEntity>>,

    /// Duration of the audio in seconds.
    pub duration: Option<u16>,

    /// Performer of the audio.
    pub performer: Option<String>,

    /// Title of the audio.
    pub title: Option<String>,
}

impl InputMediaAudio {
    pub const fn new(media: InputFile) -> Self {
        Self {
            media,
            thumbnail: None,
            caption: None,
            parse_mode: None,
            performer: None,
            title: None,
            duration: None,
            caption_entities: None,
        }
    }

    pub fn media(mut self, val: InputFile) -> Self {
        self.media = val;
        self
    }

    pub fn thumbnail(mut self, val: InputFile) -> Self {
        self.thumbnail = Some(val);
        self
    }

    pub fn caption<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.caption = Some(val.into());
        self
    }

    pub const fn parse_mode(mut self, val: ParseMode) -> Self {
        self.parse_mode = Some(val);
        self
    }

    pub fn caption_entities<C>(mut self, val: C) -> Self
    where
        C: IntoIterator<Item = MessageEntity>,
    {
        self.caption_entities = Some(val.into_iter().collect());
        self
    }

    pub const fn duration(mut self, val: u16) -> Self {
        self.duration = Some(val);
        self
    }

    pub fn performer<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.performer = Some(val.into());
        self
    }

    pub fn title<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.title = Some(val.into());
        self
    }
}

/// Represents a voice note to be sent.
///
/// [The official docs](https://core.telegram.org/bots/api#inputmediavoicenote).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputMediaVoiceNote {
    /// File to send.
    pub media: InputFile,

    /// Caption of the voice note to be sent, 0-1024 characters.
    pub caption: Option<String>,

    /// Send [Markdown] or [HTML] formatting in the caption.
    ///
    /// [Markdown]: https://core.telegram.org/bots/api#markdown-style
    /// [HTML]: https://core.telegram.org/bots/api#html-style
    pub parse_mode: Option<ParseMode>,

    /// List of special entities that appear in the caption, which can be
    /// specified instead of `parse_mode`.
    pub caption_entities: Option<Vec<MessageEntity>>,

    /// Duration of the voice note in seconds.
    pub duration: Option<u16>,
}

impl InputMediaVoiceNote {
    pub const fn new(media: InputFile) -> Self {
        Self { media, caption: None, parse_mode: None, caption_entities: None, duration: None }
    }

    pub fn media(mut self, media: InputFile) -> Self {
        self.media = media;
        self
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    pub const fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.parse_mode = Some(parse_mode);
        self
    }

    pub fn caption_entities<C>(mut self, caption_entities: C) -> Self
    where
        C: IntoIterator<Item = MessageEntity>,
    {
        self.caption_entities = Some(caption_entities.into_iter().collect());
        self
    }

    pub const fn duration(mut self, duration: u16) -> Self {
        self.duration = Some(duration);
        self
    }
}

/// Represents a general file to be sent.
///
/// [The official docs](https://core.telegram.org/bots/api#inputmediadocument).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputMediaDocument {
    /// File to send.
    pub media: InputFile,

    /// Thumbnail of the file sent; can be ignored if thumbnail generation
    /// for the file is supported server-side. The thumbnail should be in
    /// JPEG format and less than 200 kB in size. A thumbnail‘s width and
    /// height should not exceed 320. Ignored if the file is not uploaded
    /// using multipart/form-data.
    pub thumbnail: Option<InputFile>,

    /// Caption of the document to be sent, 0-1024 characters.
    pub caption: Option<String>,

    /// Send [Markdown] or [HTML], if you want Telegram apps to show [bold,
    /// italic, fixed-width text or inline URLs] in the media caption.
    ///
    /// [Markdown]: https://core.telegram.org/bots/api#markdown-style
    /// [HTML]: https://core.telegram.org/bots/api#html-style
    /// [bold, italic, fixed-width text or inline URLs]: https://core.telegram.org/bots/api#formatting-options
    pub parse_mode: Option<ParseMode>,

    /// List of special entities that appear in the caption, which can be
    /// specified instead of `parse_mode`.
    pub caption_entities: Option<Vec<MessageEntity>>,

    /// Disables automatic server-side content type detection for files uploaded
    /// using multipart/form-data. Always true, if the document is sent as part
    /// of an album.
    pub disable_content_type_detection: Option<bool>,
}

impl InputMediaDocument {
    pub const fn new(media: InputFile) -> Self {
        Self {
            media,
            thumbnail: None,
            caption: None,
            parse_mode: None,
            disable_content_type_detection: None,
            caption_entities: None,
        }
    }

    pub fn media(mut self, val: InputFile) -> Self {
        self.media = val;
        self
    }

    pub fn thumbnail(mut self, val: InputFile) -> Self {
        self.thumbnail = Some(val);
        self
    }

    pub fn caption<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.caption = Some(val.into());
        self
    }

    pub const fn parse_mode(mut self, val: ParseMode) -> Self {
        self.parse_mode = Some(val);
        self
    }

    pub fn caption_entities<C>(mut self, val: C) -> Self
    where
        C: IntoIterator<Item = MessageEntity>,
    {
        self.caption_entities = Some(val.into_iter().collect());
        self
    }
}

/// Represents a sticker to be sent in a poll.
///
/// [The official docs](https://core.telegram.org/bots/api#inputmediasticker).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputMediaSticker {
    /// Sticker to send.
    #[serde(deserialize_with = "deserialize_file_reference")]
    pub media: InputFile,

    /// Emoji associated with the sticker.
    pub emoji: Option<String>,
}

impl InputMediaSticker {
    pub const fn new(media: InputFile) -> Self {
        Self { media, emoji: None }
    }

    pub fn media(mut self, val: InputFile) -> Self {
        self.media = val;
        self
    }

    pub fn emoji<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.emoji = Some(val.into());
        self
    }
}

/// Represents a location to be sent in a poll.
///
/// [The official docs](https://core.telegram.org/bots/api#inputmedialocation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputMediaLocation {
    /// Latitude of the location.
    pub latitude: f64,

    /// Longitude of the location.
    pub longitude: f64,

    /// The radius of uncertainty for the location, measured in meters.
    pub horizontal_accuracy: Option<f64>,
}

impl InputMediaLocation {
    pub const fn new(latitude: f64, longitude: f64) -> Self {
        Self { latitude, longitude, horizontal_accuracy: None }
    }

    pub const fn horizontal_accuracy(mut self, val: f64) -> Self {
        self.horizontal_accuracy = Some(val);
        self
    }
}

/// Represents a venue to be sent in a poll.
///
/// [The official docs](https://core.telegram.org/bots/api#inputmediavenue).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputMediaVenue {
    /// Latitude of the venue.
    pub latitude: f64,

    /// Longitude of the venue.
    pub longitude: f64,

    /// Name of the venue.
    pub title: String,

    /// Address of the venue.
    pub address: String,

    /// Foursquare identifier of the venue.
    pub foursquare_id: Option<String>,

    /// Foursquare type of the venue.
    pub foursquare_type: Option<String>,

    /// Google Places identifier of the venue.
    pub google_place_id: Option<String>,

    /// Google Places type of the venue.
    pub google_place_type: Option<String>,
}

impl InputMediaVenue {
    pub fn new<T, A>(latitude: f64, longitude: f64, title: T, address: A) -> Self
    where
        T: Into<String>,
        A: Into<String>,
    {
        Self {
            latitude,
            longitude,
            title: title.into(),
            address: address.into(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
        }
    }
}

/// Represents an HTTP link to be sent in a poll option.
///
/// [The official docs](https://core.telegram.org/bots/api#inputmedialink).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputMediaLink {
    /// HTTP URL of the link to be sent.
    pub url: String,
}

impl InputMediaLink {
    pub fn new<S>(url: S) -> Self
    where
        S: Into<String>,
    {
        Self { url: url.into() }
    }
}

impl From<InputMedia> for InputFile {
    fn from(media: InputMedia) -> InputFile {
        match media {
            InputMedia::Photo(InputMediaPhoto { media, .. })
            | InputMedia::Document(InputMediaDocument { media, .. })
            | InputMedia::Audio(InputMediaAudio { media, .. })
            | InputMedia::Animation(InputMediaAnimation { media, .. })
            | InputMedia::Video(InputMediaVideo { media, .. })
            | InputMedia::LivePhoto(InputMediaLivePhoto { media, .. })
            | InputMedia::VoiceNote(InputMediaVoiceNote { media, .. }) => media,
        }
    }
}

impl InputMedia {
    /// Returns an iterator of all files in this input media
    pub(crate) fn files(&self) -> impl Iterator<Item = &InputFile> {
        use InputMedia::*;

        let files = match self {
            Photo(InputMediaPhoto { media, .. }) => [Some(media), None, None],
            Document(InputMediaDocument { media, thumbnail, .. })
            | Audio(InputMediaAudio { media, thumbnail, .. })
            | Animation(InputMediaAnimation { media, thumbnail, .. }) => {
                [Some(media), thumbnail.as_ref(), None]
            }
            Video(InputMediaVideo { media, thumbnail, cover, .. }) => {
                [Some(media), thumbnail.as_ref(), cover.as_ref()]
            }
            LivePhoto(InputMediaLivePhoto { media, photo, .. }) => [Some(media), Some(photo), None],
            VoiceNote(InputMediaVoiceNote { media, .. }) => [Some(media), None, None],
        };

        files.into_iter().flatten()
    }

    /// Returns an iterator of all files in this input media
    pub(crate) fn files_mut(&mut self) -> impl Iterator<Item = &mut InputFile> {
        use InputMedia::*;

        let files = match self {
            Photo(InputMediaPhoto { media, .. }) => [Some(media), None, None],
            Document(InputMediaDocument { media, thumbnail, .. })
            | Audio(InputMediaAudio { media, thumbnail, .. })
            | Animation(InputMediaAnimation { media, thumbnail, .. }) => {
                [Some(media), thumbnail.as_mut(), None]
            }
            Video(InputMediaVideo { media, thumbnail, cover, .. }) => {
                [Some(media), thumbnail.as_mut(), cover.as_mut()]
            }
            LivePhoto(InputMediaLivePhoto { media, photo, .. }) => [Some(media), Some(photo), None],
            VoiceNote(InputMediaVoiceNote { media, .. }) => [Some(media), None, None],
        };

        files.into_iter().flatten()
    }
}

impl InputRichMedia {
    pub(crate) fn copy_into(&self, into: &mut dyn FnMut(InputFile)) {
        match self {
            Self::Animation(InputMediaAnimation { media, thumbnail, .. })
            | Self::Audio(InputMediaAudio { media, thumbnail, .. })
            | Self::Document(InputMediaDocument { media, thumbnail, .. }) => {
                media.copy_into(into);
                thumbnail.copy_into(into);
            }
            Self::Photo(InputMediaPhoto { media, .. })
            | Self::VoiceNote(InputMediaVoiceNote { media, .. }) => media.copy_into(into),
            Self::Video(InputMediaVideo { media, thumbnail, cover, .. }) => {
                media.copy_into(into);
                thumbnail.copy_into(into);
                cover.copy_into(into);
            }
        }
    }

    pub(crate) fn move_into(&mut self, into: &mut dyn FnMut(InputFile)) {
        match self {
            Self::Animation(InputMediaAnimation { media, thumbnail, .. })
            | Self::Audio(InputMediaAudio { media, thumbnail, .. })
            | Self::Document(InputMediaDocument { media, thumbnail, .. }) => {
                media.move_into(into);
                thumbnail.move_into(into);
            }
            Self::Photo(InputMediaPhoto { media, .. })
            | Self::VoiceNote(InputMediaVoiceNote { media, .. }) => media.move_into(into),
            Self::Video(InputMediaVideo { media, thumbnail, cover, .. }) => {
                media.move_into(into);
                thumbnail.move_into(into);
                cover.move_into(into);
            }
        }
    }
}

impl InputFileLike for InputMedia {
    fn copy_into(&self, into: &mut dyn FnMut(InputFile)) {
        self.files().for_each(|file| file.copy_into(into));
    }

    fn move_into(&mut self, into: &mut dyn FnMut(InputFile)) {
        self.files_mut().for_each(|file| file.move_into(into));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photo_serialize() {
        let expected_json = r#"{"type":"photo","media":"123456"}"#;
        let photo = InputMedia::Photo(InputMediaPhoto {
            media: InputFile::file_id("123456".into()),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: false,
            has_spoiler: false,
        });

        let actual_json = serde_json::to_string(&photo).unwrap();
        assert_eq!(expected_json, actual_json);
    }

    #[test]
    fn video_serialize() {
        let expected_json = r#"{"type":"video","media":"123456"}"#;
        let video = InputMedia::Video(InputMediaVideo {
            media: InputFile::file_id("123456".into()),
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            caption: None,
            parse_mode: None,
            width: None,
            height: None,
            duration: None,
            supports_streaming: None,
            caption_entities: None,
            show_caption_above_media: false,
            has_spoiler: false,
        });

        let actual_json = serde_json::to_string(&video).unwrap();
        assert_eq!(expected_json, actual_json);
    }

    #[test]
    fn animation_serialize() {
        let expected_json = r#"{"type":"animation","media":"123456"}"#;
        let video = InputMedia::Animation(InputMediaAnimation {
            media: InputFile::file_id("123456".into()),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            width: None,
            height: None,
            duration: None,
            caption_entities: None,
            show_caption_above_media: false,
            has_spoiler: false,
        });

        let actual_json = serde_json::to_string(&video).unwrap();
        assert_eq!(expected_json, actual_json);
    }

    #[test]
    fn audio_serialize() {
        let expected_json = r#"{"type":"audio","media":"123456"}"#;
        let video = InputMedia::Audio(InputMediaAudio {
            media: InputFile::file_id("123456".into()),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            duration: None,
            performer: None,
            title: None,
            caption_entities: None,
        });

        let actual_json = serde_json::to_string(&video).unwrap();
        assert_eq!(expected_json, actual_json);
    }

    #[test]
    fn document_serialize() {
        let expected_json = r#"{"type":"document","media":"123456"}"#;
        let video = InputMedia::Document(InputMediaDocument {
            media: InputFile::file_id("123456".into()),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            disable_content_type_detection: None,
        });

        let actual_json = serde_json::to_string(&video).unwrap();
        assert_eq!(expected_json, actual_json);
    }

    #[test]
    fn live_photo_serialize() {
        let input = InputMedia::LivePhoto(InputMediaLivePhoto::new(
            InputFile::file_id("video".into()),
            InputFile::file_id("photo".into()),
        ));

        let value = serde_json::to_value(input).unwrap();
        assert_eq!(value["type"], "live_photo");
        assert_eq!(value["media"], "video");
        assert_eq!(value["photo"], "photo");
    }

    #[test]
    fn voice_note_serialize() {
        let value = serde_json::to_value(InputMedia::VoiceNote(InputMediaVoiceNote::new(
            InputFile::file_id("voice".into()),
        )))
        .unwrap();
        assert_eq!(value["type"], "voice_note");
        assert_eq!(value["media"], "voice");
    }

    #[test]
    fn voice_note_files_are_traversed() {
        let mut media = InputMedia::VoiceNote(InputMediaVoiceNote::new(InputFile::memory("voice")));

        assert_eq!(media.files().count(), 1);
        assert_eq!(media.files_mut().count(), 1);
    }

    #[test]
    fn rich_media_is_limited_and_serializes_its_tag() {
        let media = InputRichMedia::Photo(InputMediaPhoto::new(InputFile::file_id("photo".into())));
        assert_eq!(serde_json::to_value(media).unwrap()["type"], "photo");
    }

    #[test]
    fn rich_media_files_are_traversed() {
        let media = [
            InputRichMedia::Animation(InputMediaAnimation::new(InputFile::memory("animation"))),
            InputRichMedia::Audio(InputMediaAudio::new(InputFile::memory("audio"))),
            InputRichMedia::Document(InputMediaDocument::new(InputFile::memory("document"))),
            InputRichMedia::Photo(InputMediaPhoto::new(InputFile::memory("photo"))),
            InputRichMedia::Video(InputMediaVideo::new(InputFile::memory("video"))),
            InputRichMedia::VoiceNote(InputMediaVoiceNote::new(InputFile::memory("voice"))),
        ];

        let mut files = 0;
        for medium in media {
            medium.copy_into(&mut |_| files += 1);
        }
        assert_eq!(files, 6);
    }

    #[test]
    fn group_media_serializes_its_tag() {
        let cases: [(InputGroupMedia, &str); 5] = [
            (InputMediaPhoto::new(InputFile::file_id("a".into())).into(), "photo"),
            (InputMediaVideo::new(InputFile::file_id("a".into())).into(), "video"),
            (InputMediaAudio::new(InputFile::file_id("a".into())).into(), "audio"),
            (InputMediaDocument::new(InputFile::file_id("a".into())).into(), "document"),
            (
                InputMediaLivePhoto::new(
                    InputFile::file_id("a".into()),
                    InputFile::file_id("b".into()),
                )
                .into(),
                "live_photo",
            ),
        ];
        for (media, ty) in cases {
            assert_eq!(serde_json::to_value(media).unwrap()["type"], ty);
        }
    }

    #[test]
    fn group_media_rejects_unsupported() {
        let animation = InputMedia::Animation(InputMediaAnimation::new(InputFile::memory("a")));
        assert_eq!(
            InputGroupMedia::try_from(animation).unwrap_err(),
            UnsupportedGroupMedia { kind: "animation" }
        );
        let voice = InputMedia::VoiceNote(InputMediaVoiceNote::new(InputFile::memory("a")));
        assert!(InputGroupMedia::try_from(voice).is_err());

        let photo = InputMedia::Photo(InputMediaPhoto::new(InputFile::memory("a")));
        assert!(matches!(InputGroupMedia::try_from(photo), Ok(InputGroupMedia::Photo(_))));
    }

    #[test]
    fn group_media_files_are_traversed() {
        let mut media: InputGroupMedia =
            InputMediaLivePhoto::new(InputFile::memory("v"), InputFile::memory("p")).into();
        assert_eq!(media.files().count(), 2);
        assert_eq!(media.files_mut().count(), 2);

        let mut files = 0;
        media.copy_into(&mut |_| files += 1);
        assert_eq!(files, 2);
    }
}
