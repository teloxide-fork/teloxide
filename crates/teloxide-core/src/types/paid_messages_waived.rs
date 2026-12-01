use serde::{Deserialize, Serialize};

/// A service message indicating that a user used a link allowing them to send
/// messages without paying Telegram Stars.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct PaidMessagesWaived {}
