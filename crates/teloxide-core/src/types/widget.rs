use derive_more::{Display, From};
use serde::{Deserialize, Serialize};

use crate::types::{option_msg_id_as_int, Chat, MessageId, TonWalletCard, User};

/// Unique identifier of a shared widget.
#[derive(Clone, Debug, Display, Eq, From, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
#[from(&'static str, String)]
pub struct WidgetId(pub String);

/// Unique identifier of a widget query.
#[derive(Clone, Debug, Display, Eq, From, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
#[from(&'static str, String)]
pub struct WidgetQueryId(pub String);

/// An [HTML widget](https://core.telegram.org/bots/widgets) in a message.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Widget {
    /// Identifier of the widget if it is shared.
    pub id: Option<WidgetId>,
    /// Width in logical pixels, or `None` to fill the message bubble.
    pub width: Option<u32>,
    /// Height in logical pixels, or `None` if not fixed.
    pub height: Option<u32>,
    /// HTML code of the widget.
    pub html: String,
    /// Data available wherever the widget is shown, common to all messages
    /// that contain the same shared widget.
    pub public_data: Option<String>,
    /// Data specific to this message.
    pub chat_data: Option<String>,
}

/// A query from a widget in a message sent by or via the bot.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQuery {
    /// Unique identifier for this query.
    pub id: WidgetQueryId,
    /// Sender of the query.
    pub from: User,
    /// Chat containing the widget, if not sent inline.
    pub chat: Option<Chat>,
    /// Identifier of the message containing the widget, if not sent inline.
    #[serde(default, with = "option_msg_id_as_int")]
    #[cfg_attr(test, schemars(with = "Option<i32>"))]
    pub message_id: Option<MessageId>,
    /// Identifier of the inline message containing the widget, if sent inline.
    pub inline_message_id: Option<String>,
    /// Global identifier of the chat the widget was sent to.
    pub chat_instance: String,
    /// Type of the chat the widget was sent to, if sent inline.
    pub chat_type: Option<WidgetQueryChatType>,
    /// Type of the query.
    pub r#type: WidgetQueryType,
    /// Query data, 1–64 bytes.
    pub data: String,
    /// Identifier of the widget if it is shared.
    pub widget_id: Option<WidgetId>,
}

/// The type of chat that received an inline widget.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum WidgetQueryChatType {
    /// Private chat with the inline query sender.
    Sender,
    Private,
    Group,
    Supergroup,
    Channel,
}

/// A query from a forwarded message containing a shared widget created by the
/// bot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct SharedWidgetQuery {
    /// Unique identifier for this query.
    pub id: WidgetQueryId,
    /// Sender of the query.
    pub from: User,
    /// Type of the query.
    pub r#type: WidgetQueryType,
    /// Query data, 1–64 bytes.
    pub data: String,
    /// Identifier of the shared widget that sent the query.
    pub widget_id: WidgetId,
}

/// The type and type-specific data of a widget query.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WidgetQueryType {
    Data(WidgetQueryTypeData),
    SignData(WidgetQueryTypeSignData),
    SentTransaction(WidgetQueryTypeSentTransaction),
}

/// A query carrying widget data.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQueryTypeData {
    /// The user's TON wallet card, if it was sent with the query.
    pub wallet_card: Option<TonWalletCard>,
}

/// A query carrying data signed for the domain `bot<bot_id>`.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQueryTypeSignData {
    /// Wallet that signed the data.
    pub wallet: WidgetQueryWallet,
    /// JSON-serialized signed data.
    pub sign_data: String,
}

/// A query reporting a transaction sent from the user's TON wallet.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQueryTypeSentTransaction {
    /// Wallet from which the transaction was sent.
    pub wallet: WidgetQueryWallet,
    /// Value of the transaction's `msg_hash`.
    pub msg_hash: String,
}

/// A user's TON wallet as reported in a widget query.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQueryWallet {
    /// Address of the wallet.
    pub address: String,
    /// Balance as a decimal number in the smallest units of the currency.
    pub amount: String,
    /// Hex-encoded public key, if known.
    pub public_key: Option<String>,
    /// Base64-encoded serialized StateInit of the wallet contract, present
    /// whenever the public key is known.
    pub state_init: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::{from_value, json, to_value};

    use crate::types::{Message, Update, UpdateKind};

    #[test]
    fn widget_update_round_trip() {
        let json = json!({
            "update_id": 1,
            "widget_query": {
                "id": "q",
                "from": {"id": 1, "is_bot": false, "first_name": "User"},
                "chat": {"id": -1, "type": "group", "title": "Test"},
                "message_id": 2,
                "chat_instance": "instance",
                "type": {"type": "data"},
                "data": "data"
            }
        });
        let update: Update = from_value(json).unwrap();
        assert_eq!(update.from().unwrap().id.0, 1);
        assert_eq!(update.chat().unwrap().id.0, -1);
        assert!(matches!(update.kind, UpdateKind::WidgetQuery(_)));
        let encoded = to_value(update).unwrap();
        assert_eq!(encoded["widget_query"]["message_id"], 2);
        assert_eq!(encoded["widget_query"]["type"], json!({"type": "data"}));
    }

    #[test]
    fn widget_message_preserves_caption() {
        let msg: Message = from_value(json!({
            "message_id": 1,
            "date": 0,
            "chat": {"id": 1, "type": "private"},
            "widget": {"html": "<p>Hello</p>"},
            "caption": "Hello",
            "show_caption_above_media": true
        }))
        .unwrap();
        assert_eq!(msg.widget().unwrap().html, "<p>Hello</p>");
        assert_eq!(msg.caption(), Some("Hello"));
        assert!(msg.show_caption_above_media());
    }
}
