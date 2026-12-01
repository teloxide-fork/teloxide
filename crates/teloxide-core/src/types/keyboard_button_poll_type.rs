use serde::{Deserialize, Serialize};

/// This object represents type of a poll, which is allowed to be created and
/// sent when the corresponding button is pressed.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(from = "Wire", into = "Wire")]
#[cfg_attr(test, schemars(with = "Wire"))]
pub enum KeyboardButtonPollType {
    /// If `Quiz` is passed, the user will be allowed to create only polls in
    /// the quiz mode.
    Quiz,
    /// If `Regular` is passed, only regular polls will be allowed.
    Regular,
    /// If `Any` is passed, the user will be allowed to create a poll of any
    /// type.
    Any,
}

#[derive(Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
struct Wire {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    kind: Option<PollKind>,
}

#[derive(Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
enum PollKind {
    Quiz,
    Regular,
}

impl From<Wire> for KeyboardButtonPollType {
    fn from(wire: Wire) -> Self {
        match wire.kind {
            Some(PollKind::Quiz) => Self::Quiz,
            Some(PollKind::Regular) => Self::Regular,
            None => Self::Any,
        }
    }
}

impl From<KeyboardButtonPollType> for Wire {
    fn from(kind: KeyboardButtonPollType) -> Self {
        Self {
            kind: match kind {
                KeyboardButtonPollType::Quiz => Some(PollKind::Quiz),
                KeyboardButtonPollType::Regular => Some(PollKind::Regular),
                KeyboardButtonPollType::Any => None,
            },
        }
    }
}
