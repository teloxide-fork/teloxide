use serde::{Deserialize, Serialize};

use crate::types::{CustomEmojiId, UniqueGift, UniqueGiftBackdropColors};

/// The theme shown when sharing a link to a user or chat.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatShareTheme {
    Emoji(ChatShareThemeEmoji),
    UniqueGift(ChatShareThemeUniqueGift),
}

/// A chat share theme based on emoji placed on a background.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatShareThemeEmoji {
    /// Up to six regular or custom emoji.
    pub emojis: Vec<EmojiType>,
    /// Identifier of the backdrop, if not using the default background.
    pub background_backdrop_id: Option<ChatShareThemeBackdropId>,
}

/// A chat share theme based on a unique gift owned by the user or chat.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatShareThemeUniqueGift {
    /// The unique gift used for the theme.
    pub gift: Box<UniqueGift>,
}

/// A regular or custom emoji.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EmojiType {
    Emoji(EmojiTypeEmoji),
    CustomEmoji(EmojiTypeCustomEmoji),
}

/// A regular emoji.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct EmojiTypeEmoji {
    /// The emoji.
    pub emoji: String,
}

/// A custom emoji.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct EmojiTypeCustomEmoji {
    /// Identifier of the custom emoji.
    pub custom_emoji_id: CustomEmojiId,
}

/// Unique identifier of a chat share theme backdrop.
#[derive(Clone, Copy, Debug, derive_more::Display, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct ChatShareThemeBackdropId(pub i64);

/// Available backdrops for chat share themes.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatShareThemeBackdrops {
    /// List of available backdrops.
    pub backdrops: Vec<ChatShareThemeBackdrop>,
}

/// A backdrop used as the background of a chat share theme.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatShareThemeBackdrop {
    /// Unique identifier of the backdrop.
    pub id: ChatShareThemeBackdropId,
    /// Name of the backdrop.
    pub name: String,
    /// Colors of the backdrop.
    pub colors: UniqueGiftBackdropColors,
}
