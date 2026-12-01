use serde::{Deserialize, Serialize};

/// Style of a keyboard button.
///
/// [The official docs](https://core.telegram.org/bots/api#keyboardbutton).
#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum ButtonStyle {
    Danger,
    Success,
    Primary,
    /// A style unknown to this version of the library.
    #[serde(other)]
    #[cfg_attr(test, schemars(skip))]
    Unknown,
}

impl ButtonStyle {
    pub(crate) fn is_none_or_unknown(style: &Option<Self>) -> bool {
        matches!(style, None | Some(Self::Unknown))
    }
}
