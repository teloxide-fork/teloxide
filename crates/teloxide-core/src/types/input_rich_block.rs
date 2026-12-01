use serde::{ser::SerializeStruct, Serialize};

use crate::types::{
    InputFile, InputFileLike, InputMediaAnimation, InputMediaAudio, InputMediaDocument,
    InputMediaPhoto, InputMediaVideo, InputMediaVoiceNote, Location, RichBlockCaption,
    RichBlockTableCell, RichMessageButton, RichText,
};

/// A block in a rich formatted message to be sent.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InputRichBlock {
    Paragraph(InputRichBlockParagraph),
    #[serde(rename = "heading")]
    Heading(InputRichBlockSectionHeading),
    #[serde(rename = "pre")]
    Pre(InputRichBlockPreformatted),
    Footer(InputRichBlockFooter),
    Divider(InputRichBlockDivider),
    MathematicalExpression(InputRichBlockMathematicalExpression),
    Anchor(InputRichBlockAnchor),
    List(InputRichBlockList),
    #[serde(rename = "blockquote")]
    BlockQuotation(InputRichBlockBlockQuotation),
    #[serde(rename = "expandable_blockquote")]
    ExpandableBlockQuotation(InputRichBlockExpandableBlockQuotation),
    #[serde(rename = "pullquote")]
    PullQuotation(InputRichBlockPullQuotation),
    Collage(InputRichBlockCollage),
    Slideshow(InputRichBlockSlideshow),
    Table(InputRichBlockTable),
    Details(InputRichBlockDetails),
    Map(InputRichBlockMap),
    Buttons(InputRichBlockButtons),
    Animation(InputRichBlockAnimation),
    Audio(InputRichBlockAudio),
    Document(InputRichBlockDocument),
    Photo(InputRichBlockPhoto),
    Video(InputRichBlockVideo),
    VoiceNote(InputRichBlockVoiceNote),
    Thinking(InputRichBlockThinking),
}

macro_rules! text_block {
    ($name:ident) => {
        #[derive(Clone, Debug, PartialEq, Serialize)]
        #[cfg_attr(test, derive(schemars::JsonSchema))]
        pub struct $name {
            pub text: RichText,
        }
        impl $name {
            pub fn new(text: RichText) -> Self {
                Self { text }
            }
            pub fn text(mut self, text: RichText) -> Self {
                self.text = text;
                self
            }
        }
    };
}

/// An item of a rich-message list.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockListItem {
    pub blocks: Vec<InputRichBlock>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_checkbox: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_checked: bool,
    pub value: Option<i64>,
    /// The ordered-list label style, not the block discriminator.
    #[serde(rename = "type")]
    pub r#type: Option<String>,
}

impl InputRichBlockListItem {
    pub fn new(blocks: Vec<InputRichBlock>) -> Self {
        Self { blocks, has_checkbox: false, is_checked: false, value: None, r#type: None }
    }
    pub fn has_checkbox(mut self, value: bool) -> Self {
        self.has_checkbox = value;
        self
    }
    pub fn is_checked(mut self, value: bool) -> Self {
        self.is_checked = value;
        self
    }
    pub const fn value(mut self, value: i64) -> Self {
        self.value = Some(value);
        self
    }
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }
}

text_block!(InputRichBlockParagraph);

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockSectionHeading {
    pub text: RichText,
    pub size: i64,
}
impl InputRichBlockSectionHeading {
    pub fn new(text: RichText, size: i64) -> Self {
        Self { text, size }
    }
    pub fn text(mut self, text: RichText) -> Self {
        self.text = text;
        self
    }
    pub const fn size(mut self, size: i64) -> Self {
        self.size = size;
        self
    }
}

#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockPreformatted {
    pub text: RichText,
    pub language: Option<String>,
}
impl InputRichBlockPreformatted {
    pub fn new(text: RichText) -> Self {
        Self { text, language: None }
    }
    pub fn text(mut self, text: RichText) -> Self {
        self.text = text;
        self
    }
    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }
}

text_block!(InputRichBlockFooter);

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockDivider {}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockMathematicalExpression {
    pub expression: String,
}
impl InputRichBlockMathematicalExpression {
    pub fn new(expression: impl Into<String>) -> Self {
        Self { expression: expression.into() }
    }
    pub fn expression(mut self, expression: impl Into<String>) -> Self {
        self.expression = expression.into();
        self
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockAnchor {
    pub name: String,
}
impl InputRichBlockAnchor {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockList {
    pub items: Vec<InputRichBlockListItem>,
}
impl InputRichBlockList {
    pub fn new(items: Vec<InputRichBlockListItem>) -> Self {
        Self { items }
    }
    pub fn items(mut self, items: Vec<InputRichBlockListItem>) -> Self {
        self.items = items;
        self
    }
}

#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockBlockQuotation {
    pub blocks: Vec<InputRichBlock>,
    pub credit: Option<RichText>,
}
impl InputRichBlockBlockQuotation {
    pub fn new(blocks: Vec<InputRichBlock>) -> Self {
        Self { blocks, credit: None }
    }
    pub fn blocks(mut self, blocks: Vec<InputRichBlock>) -> Self {
        self.blocks = blocks;
        self
    }
    pub fn credit(mut self, credit: RichText) -> Self {
        self.credit = Some(credit);
        self
    }
}

#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockPullQuotation {
    pub text: RichText,
    pub credit: Option<RichText>,
}

/// An expandable block quotation.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockExpandableBlockQuotation {
    /// Content of the block.
    pub blocks: Vec<InputRichBlock>,
    /// Credit of the block, if any.
    pub credit: Option<RichText>,
}
impl InputRichBlockExpandableBlockQuotation {
    /// Creates an expandable quotation containing the given blocks.
    #[must_use]
    pub fn new(blocks: Vec<InputRichBlock>) -> Self {
        Self { blocks, credit: None }
    }
    /// Replaces the quoted blocks.
    #[must_use]
    pub fn blocks(mut self, blocks: Vec<InputRichBlock>) -> Self {
        self.blocks = blocks;
        self
    }
    /// Sets the credit for the quotation.
    #[must_use]
    pub fn credit(mut self, credit: RichText) -> Self {
        self.credit = Some(credit);
        self
    }
}
impl InputRichBlockPullQuotation {
    pub fn new(text: RichText) -> Self {
        Self { text, credit: None }
    }
    pub fn text(mut self, text: RichText) -> Self {
        self.text = text;
        self
    }
    pub fn credit(mut self, credit: RichText) -> Self {
        self.credit = Some(credit);
        self
    }
}

macro_rules! block_collection {
    ($name:ident) => {
        #[serde_with::skip_serializing_none]
        #[derive(Clone, Debug, PartialEq, Serialize)]
        #[cfg_attr(test, derive(schemars::JsonSchema))]
        pub struct $name {
            pub blocks: Vec<InputRichBlock>,
            pub caption: Option<RichBlockCaption>,
        }
        impl $name {
            pub fn new(blocks: Vec<InputRichBlock>) -> Self {
                Self { blocks, caption: None }
            }
            pub fn blocks(mut self, blocks: Vec<InputRichBlock>) -> Self {
                self.blocks = blocks;
                self
            }
            pub fn caption(mut self, caption: RichBlockCaption) -> Self {
                self.caption = Some(caption);
                self
            }
        }
    };
}
block_collection!(InputRichBlockCollage);
block_collection!(InputRichBlockSlideshow);

#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockTable {
    pub cells: Vec<Vec<RichBlockTableCell>>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_bordered: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_striped: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_compact: bool,
    pub caption: Option<RichText>,
}
impl InputRichBlockTable {
    pub fn new(cells: Vec<Vec<RichBlockTableCell>>) -> Self {
        Self { cells, is_bordered: false, is_striped: false, is_compact: false, caption: None }
    }
    pub fn cells(mut self, cells: Vec<Vec<RichBlockTableCell>>) -> Self {
        self.cells = cells;
        self
    }
    pub fn is_bordered(mut self, value: bool) -> Self {
        self.is_bordered = value;
        self
    }
    pub fn is_striped(mut self, value: bool) -> Self {
        self.is_striped = value;
        self
    }
    pub fn is_compact(mut self, value: bool) -> Self {
        self.is_compact = value;
        self
    }
    pub fn caption(mut self, caption: RichText) -> Self {
        self.caption = Some(caption);
        self
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockDetails {
    pub summary: RichText,
    pub blocks: Vec<InputRichBlock>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_open: bool,
}
impl InputRichBlockDetails {
    pub fn new(summary: RichText, blocks: Vec<InputRichBlock>) -> Self {
        Self { summary, blocks, is_open: false }
    }
    pub fn summary(mut self, summary: RichText) -> Self {
        self.summary = summary;
        self
    }
    pub fn blocks(mut self, blocks: Vec<InputRichBlock>) -> Self {
        self.blocks = blocks;
        self
    }
    pub fn is_open(mut self, value: bool) -> Self {
        self.is_open = value;
        self
    }
}

#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockMap {
    pub location: Location,
    pub zoom: Option<i64>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub caption: Option<RichBlockCaption>,
}

/// A row of buttons in a rich formatted message.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockButtons {
    pub buttons: Vec<RichMessageButton>,
    pub align: Option<String>,
}
impl InputRichBlockButtons {
    pub fn new(buttons: Vec<RichMessageButton>) -> Self {
        Self { buttons, align: None }
    }
    pub fn buttons(mut self, buttons: Vec<RichMessageButton>) -> Self {
        self.buttons = buttons;
        self
    }
    pub fn align(mut self, align: impl Into<String>) -> Self {
        self.align = Some(align.into());
        self
    }
}
impl InputRichBlockMap {
    /// Creates a map with explicit zoom and dimensions.
    pub const fn new(location: Location, zoom: i64, width: i64, height: i64) -> Self {
        Self { location, zoom: Some(zoom), width: Some(width), height: Some(height), caption: None }
    }
    /// Creates a map without dimensions, allowing Telegram to choose them.
    pub const fn without_dimensions(location: Location, zoom: i64) -> Self {
        Self { location, zoom: Some(zoom), width: None, height: None, caption: None }
    }
    pub const fn location(mut self, location: Location) -> Self {
        self.location = location;
        self
    }
    pub const fn zoom(mut self, zoom: i64) -> Self {
        self.zoom = Some(zoom);
        self
    }
    pub const fn width(mut self, width: i64) -> Self {
        self.width = Some(width);
        self
    }
    pub const fn height(mut self, height: i64) -> Self {
        self.height = Some(height);
        self
    }
    pub fn caption(mut self, caption: RichBlockCaption) -> Self {
        self.caption = Some(caption);
        self
    }
}

macro_rules! media_block {
    ($name:ident, $field:ident, $media:ty, $media_type:literal) => {
        #[derive(Clone, Debug, PartialEq)]
        #[cfg_attr(test, derive(schemars::JsonSchema))]
        pub struct $name {
            pub $field: $media,
            pub caption: Option<RichBlockCaption>,
        }
        impl $name {
            pub fn new($field: $media) -> Self {
                Self { $field, caption: None }
            }
            pub fn $field(mut self, $field: $media) -> Self {
                self.$field = $field;
                self
            }
            pub fn caption(mut self, caption: RichBlockCaption) -> Self {
                self.caption = Some(caption);
                self
            }
        }

        impl Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                #[derive(Serialize)]
                struct TypedMedia<'a, T: Serialize> {
                    #[serde(rename = "type")]
                    r#type: &'static str,
                    #[serde(flatten)]
                    media: &'a T,
                }

                let mut state = serializer.serialize_struct(stringify!($name), 2)?;
                state.serialize_field(
                    stringify!($field),
                    &TypedMedia { r#type: $media_type, media: &self.$field },
                )?;
                if let Some(caption) = &self.caption {
                    state.serialize_field("caption", caption)?;
                }
                state.end()
            }
        }
    };
}
media_block!(InputRichBlockAnimation, animation, InputMediaAnimation, "animation");
media_block!(InputRichBlockAudio, audio, InputMediaAudio, "audio");
media_block!(InputRichBlockDocument, document, InputMediaDocument, "document");
media_block!(InputRichBlockPhoto, photo, InputMediaPhoto, "photo");
media_block!(InputRichBlockVideo, video, InputMediaVideo, "video");
media_block!(InputRichBlockVoiceNote, voice_note, InputMediaVoiceNote, "voice_note");
text_block!(InputRichBlockThinking);

impl InputFileLike for InputRichBlock {
    fn copy_into(&self, into: &mut dyn FnMut(InputFile)) {
        match self {
            Self::List(list) => list
                .items
                .iter()
                .flat_map(|item| &item.blocks)
                .for_each(|block| block.copy_into(into)),
            Self::BlockQuotation(block) => {
                block.blocks.iter().for_each(|block| block.copy_into(into));
            }
            Self::ExpandableBlockQuotation(block) => {
                block.blocks.iter().for_each(|block| block.copy_into(into));
            }
            Self::Collage(block) => {
                block.blocks.iter().for_each(|block| block.copy_into(into));
            }
            Self::Slideshow(block) => {
                block.blocks.iter().for_each(|block| block.copy_into(into));
            }
            Self::Details(block) => block.blocks.iter().for_each(|block| block.copy_into(into)),
            Self::Animation(block) => {
                block.animation.media.copy_into(into);
                block.animation.thumbnail.copy_into(into);
            }
            Self::Audio(block) => {
                block.audio.media.copy_into(into);
                block.audio.thumbnail.copy_into(into);
            }
            Self::Document(block) => {
                block.document.media.copy_into(into);
                block.document.thumbnail.copy_into(into);
            }
            Self::Photo(block) => block.photo.media.copy_into(into),
            Self::Video(block) => {
                block.video.media.copy_into(into);
                block.video.thumbnail.copy_into(into);
                block.video.cover.copy_into(into);
            }
            Self::VoiceNote(block) => block.voice_note.media.copy_into(into),
            Self::Paragraph(_)
            | Self::Heading(_)
            | Self::Pre(_)
            | Self::Footer(_)
            | Self::Divider(_)
            | Self::MathematicalExpression(_)
            | Self::Anchor(_)
            | Self::PullQuotation(_)
            | Self::Table(_)
            | Self::Map(_)
            | Self::Buttons(_)
            | Self::Thinking(_) => {}
        }
    }

    fn move_into(&mut self, into: &mut dyn FnMut(InputFile)) {
        match self {
            Self::List(list) => list
                .items
                .iter_mut()
                .flat_map(|item| &mut item.blocks)
                .for_each(|block| block.move_into(into)),
            Self::BlockQuotation(block) => {
                block.blocks.iter_mut().for_each(|block| block.move_into(into));
            }
            Self::ExpandableBlockQuotation(block) => {
                block.blocks.iter_mut().for_each(|block| block.move_into(into));
            }
            Self::Collage(block) => {
                block.blocks.iter_mut().for_each(|block| block.move_into(into));
            }
            Self::Slideshow(block) => {
                block.blocks.iter_mut().for_each(|block| block.move_into(into));
            }
            Self::Details(block) => block.blocks.iter_mut().for_each(|block| block.move_into(into)),
            Self::Animation(block) => {
                block.animation.media.move_into(into);
                block.animation.thumbnail.move_into(into);
            }
            Self::Audio(block) => {
                block.audio.media.move_into(into);
                block.audio.thumbnail.move_into(into);
            }
            Self::Document(block) => {
                block.document.media.move_into(into);
                block.document.thumbnail.move_into(into);
            }
            Self::Photo(block) => block.photo.media.move_into(into),
            Self::Video(block) => {
                block.video.media.move_into(into);
                block.video.thumbnail.move_into(into);
                block.video.cover.move_into(into);
            }
            Self::VoiceNote(block) => block.voice_note.media.move_into(into),
            Self::Paragraph(_)
            | Self::Heading(_)
            | Self::Pre(_)
            | Self::Footer(_)
            | Self::Divider(_)
            | Self::MathematicalExpression(_)
            | Self::Anchor(_)
            | Self::PullQuotation(_)
            | Self::Table(_)
            | Self::Map(_)
            | Self::Buttons(_)
            | Self::Thinking(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{InputFile, InputMedia, InputMediaDocument, InputMediaVoiceNote};

    fn text(text: &str) -> RichText {
        RichText::Plain(text.into())
    }

    #[test]
    fn serializes_every_discriminator() {
        let text = || text("x");
        let blocks = vec![
            (InputRichBlock::Paragraph(InputRichBlockParagraph::new(text())), "paragraph"),
            (InputRichBlock::Heading(InputRichBlockSectionHeading::new(text(), 1)), "heading"),
            (InputRichBlock::Pre(InputRichBlockPreformatted::new(text())), "pre"),
            (InputRichBlock::Footer(InputRichBlockFooter::new(text())), "footer"),
            (InputRichBlock::Divider(InputRichBlockDivider {}), "divider"),
            (
                InputRichBlock::MathematicalExpression(InputRichBlockMathematicalExpression::new(
                    "x",
                )),
                "mathematical_expression",
            ),
            (InputRichBlock::Anchor(InputRichBlockAnchor::new("x")), "anchor"),
            (InputRichBlock::List(InputRichBlockList::new(vec![])), "list"),
            (
                InputRichBlock::BlockQuotation(InputRichBlockBlockQuotation::new(vec![])),
                "blockquote",
            ),
            (InputRichBlock::PullQuotation(InputRichBlockPullQuotation::new(text())), "pullquote"),
            (InputRichBlock::Collage(InputRichBlockCollage::new(vec![])), "collage"),
            (InputRichBlock::Slideshow(InputRichBlockSlideshow::new(vec![])), "slideshow"),
            (InputRichBlock::Table(InputRichBlockTable::new(vec![])), "table"),
            (InputRichBlock::Details(InputRichBlockDetails::new(text(), vec![])), "details"),
            (
                InputRichBlock::Map(InputRichBlockMap::new(
                    Location {
                        longitude: 1.0,
                        latitude: 2.0,
                        horizontal_accuracy: None,
                        live_period: None,
                        heading: None,
                        proximity_alert_radius: None,
                    },
                    13,
                    1,
                    1,
                )),
                "map",
            ),
            (
                InputRichBlock::Animation(InputRichBlockAnimation::new(InputMediaAnimation::new(
                    InputFile::file_id("a".into()),
                ))),
                "animation",
            ),
            (
                InputRichBlock::Audio(InputRichBlockAudio::new(InputMediaAudio::new(
                    InputFile::file_id("a".into()),
                ))),
                "audio",
            ),
            (
                InputRichBlock::Photo(InputRichBlockPhoto::new(InputMediaPhoto::new(
                    InputFile::file_id("a".into()),
                ))),
                "photo",
            ),
            (
                InputRichBlock::Video(InputRichBlockVideo::new(InputMediaVideo::new(
                    InputFile::file_id("a".into()),
                ))),
                "video",
            ),
            (
                InputRichBlock::VoiceNote(InputRichBlockVoiceNote::new(InputMediaVoiceNote::new(
                    InputFile::file_id("a".into()),
                ))),
                "voice_note",
            ),
            (InputRichBlock::Thinking(InputRichBlockThinking::new(text())), "thinking"),
        ];
        for (block, ty) in blocks {
            assert_eq!(serde_json::to_value(block).unwrap()["type"], ty);
        }
    }

    #[test]
    fn serializes_nested_list_and_list_style_type() {
        let block =
            InputRichBlock::List(InputRichBlockList::new(vec![InputRichBlockListItem::new(vec![
                InputRichBlock::Paragraph(InputRichBlockParagraph::new(text("item"))),
            ])
            .r#type("a")]));
        let value = serde_json::to_value(block).unwrap();
        assert_eq!(value["items"][0]["type"], "a");
        assert_eq!(value["items"][0]["blocks"][0]["type"], "paragraph");
        assert!(value["items"][0].get("label").is_none());
    }

    #[test]
    fn map_dimensions_are_optional_in_the_schema() {
        let schema = serde_json::to_value(schemars::schema_for!(InputRichBlockMap)).unwrap();
        let required = schema["required"].as_array().unwrap();

        for field in ["zoom", "width", "height"] {
            assert!(!required.iter().any(|value| value == field));
            assert!(schema["properties"][field]["type"]
                .as_array()
                .unwrap()
                .iter()
                .any(|value| value == "null"));
        }

        let location = Location {
            longitude: 1.0,
            latitude: 2.0,
            horizontal_accuracy: None,
            live_period: None,
            heading: None,
            proximity_alert_radius: None,
        };
        let empty =
            serde_json::to_value(InputRichBlockMap::without_dimensions(location, 13)).unwrap();
        assert_eq!(empty["zoom"], 13);
        assert!(empty.get("width").is_none());
        assert!(empty.get("height").is_none());

        let configured =
            serde_json::to_value(InputRichBlockMap::new(location, 13, 640, 480)).unwrap();
        assert_eq!(configured["zoom"], 13);
        assert_eq!(configured["width"], 640);
        assert_eq!(configured["height"], 480);
    }

    #[test]
    fn serializes_rich_text_captions_and_typed_media_fields() {
        let caption = RichBlockCaption { text: text("caption"), credit: Some(text("credit")) };
        let animation = InputRichBlock::Animation(
            InputRichBlockAnimation::new(InputMediaAnimation::new(InputFile::file_id("id".into())))
                .caption(caption),
        );

        let value = serde_json::to_value(animation).unwrap();
        assert_eq!(value["animation"]["type"], "animation");
        assert!(value.get("media").is_none());
        assert_eq!(value["caption"]["text"], "caption");
        assert_eq!(value["caption"]["credit"], "credit");
    }

    #[test]
    fn serializes_voice_note_media() {
        let value = serde_json::to_value(InputMedia::VoiceNote(InputMediaVoiceNote::new(
            InputFile::file_id("voice".into()),
        )))
        .unwrap();
        assert_eq!(value["type"], "voice_note");
        assert_eq!(value["media"], "voice");
    }

    #[test]
    fn serializes_new_variants_and_discovers_document_uploads() {
        let document = InputFile::memory("document");
        let thumbnail = InputFile::memory("thumbnail");
        let document_wire = serde_json::to_value(&document).unwrap();
        let thumbnail_wire = serde_json::to_value(&thumbnail).unwrap();
        let mut block = InputRichBlock::Document(InputRichBlockDocument::new(
            InputMediaDocument::new(document).thumbnail(thumbnail),
        ));
        let mut files = vec![];

        block.copy_into(&mut |file| files.push(file));
        assert_eq!(files.len(), 2);
        assert_eq!(serde_json::to_value(&files[0]).unwrap(), document_wire);
        assert_eq!(serde_json::to_value(&files[1]).unwrap(), thumbnail_wire);
        block.move_into(&mut |file| files.push(file));
        assert_eq!(files.len(), 4);

        assert_eq!(
            serde_json::to_value(InputRichBlock::Buttons(InputRichBlockButtons::new(vec![])))
                .unwrap()["type"],
            "buttons"
        );
        assert_eq!(
            serde_json::to_value(InputRichBlock::ExpandableBlockQuotation(
                InputRichBlockExpandableBlockQuotation::new(vec![InputRichBlock::Paragraph(
                    InputRichBlockParagraph::new(text("quote"))
                ),]),
            ))
            .unwrap()["type"],
            "expandable_blockquote"
        );
        assert_eq!(serde_json::to_value(&block).unwrap()["type"], "document");
        assert_eq!(
            serde_json::to_value(InputRichBlockTable::new(vec![]).is_compact(true)).unwrap()
                ["is_compact"],
            true
        );
    }

    #[test]
    fn expandable_quotation_discovers_nested_uploads() {
        let mut quotation = InputRichBlock::ExpandableBlockQuotation(
            InputRichBlockExpandableBlockQuotation::new(vec![InputRichBlock::Document(
                InputRichBlockDocument::new(InputMediaDocument::new(InputFile::memory("quoted"))),
            )]),
        );
        let json = serde_json::to_value(&quotation).unwrap();
        assert_eq!(json["blocks"][0]["type"], "document");
        assert!(json.get("text").is_none());

        let mut copies = vec![];
        let mut moved = vec![];
        quotation.copy_into(&mut |file| copies.push(file));
        quotation.move_into(&mut |file| moved.push(file));
        assert_eq!(copies.len(), 1);
        assert_eq!(moved.len(), 1);
        for file in [copies.pop().unwrap(), moved.pop().unwrap()] {
            assert_eq!(
                serde_json::to_value(&file).unwrap(),
                json["blocks"][0]["document"]["media"]
            );
        }
    }
}
