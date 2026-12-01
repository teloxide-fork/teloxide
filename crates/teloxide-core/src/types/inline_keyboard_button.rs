use crate::types::{
    ButtonStyle, CallbackGame, CopyTextButton, CustomEmojiId, DisabledButton, LoginUrl,
    SwitchInlineQueryChosenChat, True, WebAppInfo,
};
use serde::{Deserialize, Serialize};

/// This object represents one button of an inline keyboard.
///
/// [The official docs](https://core.telegram.org/bots/api#inlinekeyboardbutton).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InlineKeyboardButton {
    /// Label text on the button.
    pub text: String,

    /// Unique identifier of the custom emoji shown before the text of the
    /// button. Can only be used by bots that purchased additional usernames
    /// on Fragment or in the messages directly sent by the bot to private,
    /// group and supergroup chats if the owner of the bot has a Telegram
    /// Premium subscription.
    pub icon_custom_emoji_id: Option<CustomEmojiId>,

    /// Style of the button. If omitted, then an app-specific style is used.
    #[serde(skip_serializing_if = "ButtonStyle::is_none_or_unknown")]
    pub style: Option<ButtonStyle>,

    #[serde(flatten)]
    pub kind: InlineKeyboardButtonKind,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[cfg_attr(test, derive(schemars::JsonSchema), schemars(rename_all = "snake_case"))]
pub enum InlineKeyboardButtonKind {
    /// HTTP or `tg://` url to be opened when button is pressed.
    ///
    /// Links in the form of `tg://user?id=<user_id>` can be used to mention a
    /// user by their ID without using a username, if this is allowed by
    /// their privacy settings.
    Url(reqwest::Url),

    /// An HTTPS URL used to automatically authorize the user. Can be used as a
    /// replacement for the [Telegram Login Widget].
    ///
    /// [Telegram Login Widget]: https://core.telegram.org/widgets/login
    LoginUrl(LoginUrl),

    /// Data to be sent in a [`CallbackQuery`] to the bot when button is
    /// pressed, 1-64 bytes.
    ///
    /// [`CallbackQuery`]: crate::types::CallbackQuery
    CallbackData(String),

    /// Description of the [Web App] that will be launched when the user presses
    /// the button. The Web App will be able to send an arbitrary message on
    /// behalf of the user using the method [`AnswerWebAppQuery`]. Available
    /// only in private chats between a user and the bot. Not supported for
    /// messages sent on behalf of a Telegram Business account.
    ///
    /// [Web App]: https://core.telegram.org/bots/webapps
    /// [`AnswerWebAppQuery`]: crate::payloads::AnswerWebAppQuery
    WebApp(WebAppInfo),

    /// If set, pressing the button will prompt the user to select one of their
    /// chats, open that chat and insert the bot‘s username and the specified
    /// inline query in the input field. Can be empty, in which case just the
    /// bot’s username will be inserted. Not supported for messages sent on
    /// behalf of a Telegram Business account.
    ///
    /// Note: This offers an easy way for users to start using your bot in
    /// [inline mode] when they are currently in a private chat with it.
    /// Especially useful when combined with [switch_pm…] actions – in this
    /// case the user will be automatically returned to the chat they
    /// switched from, skipping the chat selection screen.
    ///
    /// [inline mode]: https://core.telegram.org/bots/inline
    /// [switch_pm…]: crate::payloads::AnswerInlineQuery
    SwitchInlineQuery(String),

    /// If set, pressing the button will insert the bot‘s username and the
    /// specified inline query in the current chat's input field.
    /// Can be empty, in which case only the bot’s username will be
    /// inserted.
    ///
    /// This offers a quick way for the user to open your bot in inline mode in
    /// the same chat – good for selecting something from multiple options. Not
    /// supported in channels and for messages sent on behalf of a Telegram
    /// Business account.
    SwitchInlineQueryCurrentChat(String),

    /// If set, pressing the button will prompt the user to select one of their
    /// chats of the specified type, open that chat and insert the bot's
    /// username and the specified inline query in the input field. Not
    /// supported for messages sent on behalf of a Telegram Business account.
    SwitchInlineQueryChosenChat(SwitchInlineQueryChosenChat),

    /// Description of the button that copies the specified text to the
    /// clipboard.
    CopyText(CopyTextButton),

    /// Marks the button as unavailable.
    Disabled(DisabledButton),

    /// Description of the game that will be launched when the user presses the
    /// button.
    ///
    /// ## Note
    ///
    /// This type of button **must** always be the first button in the first
    /// row.
    CallbackGame(CallbackGame),

    /// Specify True, to send a [Pay button].
    ///
    /// ## Note
    ///
    /// This type of button **must** always be the first button in the first
    /// row.
    ///
    /// [Pay button]: https://core.telegram.org/bots/api#payments
    Pay(True),
    /// A button action unknown to this version of the library.
    #[cfg_attr(test, schemars(skip))]
    Unknown(serde_json::Value),
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum KnownInlineKeyboardButtonKindRef<'a> {
    Url(&'a reqwest::Url),
    LoginUrl(&'a LoginUrl),
    CallbackData(&'a str),
    WebApp(&'a WebAppInfo),
    SwitchInlineQuery(&'a str),
    SwitchInlineQueryCurrentChat(&'a str),
    SwitchInlineQueryChosenChat(&'a SwitchInlineQueryChosenChat),
    CopyText(&'a CopyTextButton),
    CallbackGame(&'a CallbackGame),
    Pay(&'a True),
    Disabled(&'a DisabledButton),
}

impl Serialize for InlineKeyboardButtonKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let known = match self {
            Self::Url(v) => KnownInlineKeyboardButtonKindRef::Url(v),
            Self::LoginUrl(v) => KnownInlineKeyboardButtonKindRef::LoginUrl(v),
            Self::CallbackData(v) => KnownInlineKeyboardButtonKindRef::CallbackData(v),
            Self::WebApp(v) => KnownInlineKeyboardButtonKindRef::WebApp(v),
            Self::SwitchInlineQuery(v) => KnownInlineKeyboardButtonKindRef::SwitchInlineQuery(v),
            Self::SwitchInlineQueryCurrentChat(v) => {
                KnownInlineKeyboardButtonKindRef::SwitchInlineQueryCurrentChat(v)
            }
            Self::SwitchInlineQueryChosenChat(v) => {
                KnownInlineKeyboardButtonKindRef::SwitchInlineQueryChosenChat(v)
            }
            Self::CopyText(v) => KnownInlineKeyboardButtonKindRef::CopyText(v),
            Self::CallbackGame(v) => KnownInlineKeyboardButtonKindRef::CallbackGame(v),
            Self::Pay(v) => KnownInlineKeyboardButtonKindRef::Pay(v),
            Self::Disabled(v) => KnownInlineKeyboardButtonKindRef::Disabled(v),
            Self::Unknown(value) => return value.serialize(serializer),
        };

        known.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for InlineKeyboardButtonKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct InlineKeyboardButtonKindVisitor;

        impl<'de> serde::de::Visitor<'de> for InlineKeyboardButtonKindVisitor {
            type Value = InlineKeyboardButtonKind;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("an inline keyboard button action")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                use InlineKeyboardButtonKind::*;
                let mut action = None;
                let mut unknown = serde_json::Map::new();
                while let Some(key) = map.next_key::<std::borrow::Cow<'de, str>>()? {
                    let next = match key.as_ref() {
                        "disabled" => map.next_value::<Option<_>>()?.map(Disabled),
                        "url" => map.next_value::<Option<_>>()?.map(Url),
                        "login_url" => map.next_value::<Option<_>>()?.map(LoginUrl),
                        "callback_data" => map.next_value::<Option<_>>()?.map(CallbackData),
                        "web_app" => map.next_value::<Option<_>>()?.map(WebApp),
                        "switch_inline_query" => {
                            map.next_value::<Option<_>>()?.map(SwitchInlineQuery)
                        }
                        "switch_inline_query_current_chat" => {
                            map.next_value::<Option<_>>()?.map(SwitchInlineQueryCurrentChat)
                        }
                        "switch_inline_query_chosen_chat" => {
                            map.next_value::<Option<_>>()?.map(SwitchInlineQueryChosenChat)
                        }
                        "copy_text" => map.next_value::<Option<_>>()?.map(CopyText),
                        "callback_game" => map.next_value::<Option<_>>()?.map(CallbackGame),
                        "pay" => map.next_value::<Option<_>>()?.map(Pay),
                        _ => {
                            unknown.insert(key.into_owned(), map.next_value()?);
                            None
                        }
                    };
                    if let Some(next) = next {
                        if action.replace(next).is_some() {
                            return Err(serde::de::Error::custom(
                                "multiple inline keyboard button actions",
                            ));
                        }
                    }
                }
                Ok(action.unwrap_or_else(|| Unknown(unknown.into())))
            }
        }

        deserializer.deserialize_map(InlineKeyboardButtonKindVisitor)
    }
}

impl InlineKeyboardButton {
    /// Creates a new `InlineKeyboardButton`.
    pub fn new<S>(text: S, kind: InlineKeyboardButtonKind) -> Self
    where
        S: Into<String>,
    {
        Self { text: text.into(), icon_custom_emoji_id: None, style: None, kind }
    }

    /// Constructor for `InlineKeyboardButton` with [`Url`] kind.
    ///
    /// [`Url`]: InlineKeyboardButtonKind::Url
    pub fn url<T>(text: T, url: reqwest::Url) -> Self
    where
        T: Into<String>,
    {
        Self::new(text, InlineKeyboardButtonKind::Url(url))
    }

    /// Constructor for `InlineKeyboardButton` with [`LoginUrl`] kind.
    ///
    /// [`LoginUrl`]: InlineKeyboardButtonKind::LoginUrl
    pub fn login<T>(text: T, url: LoginUrl) -> Self
    where
        T: Into<String>,
    {
        Self::new(text, InlineKeyboardButtonKind::LoginUrl(url))
    }

    /// Constructor for `InlineKeyboardButton` with [`CallbackData`] kind.
    ///
    /// [`CallbackData`]: InlineKeyboardButtonKind::CallbackData
    pub fn callback<T, C>(text: T, callback_data: C) -> Self
    where
        T: Into<String>,
        C: Into<String>,
    {
        Self::new(text, InlineKeyboardButtonKind::CallbackData(callback_data.into()))
    }

    /// Constructor for `InlineKeyboardButton` with [`WebApp`] kind.
    ///
    /// [`WebApp`]: InlineKeyboardButtonKind::WebApp
    pub fn web_app<T>(text: T, info: WebAppInfo) -> Self
    where
        T: Into<String>,
    {
        Self::new(text, InlineKeyboardButtonKind::WebApp(info))
    }

    /// Constructor for `InlineKeyboardButton` with [`SwitchInlineQuery`] kind.
    ///
    /// [`SwitchInlineQuery`]: InlineKeyboardButtonKind::SwitchInlineQuery
    pub fn switch_inline_query<T, Q>(text: T, switch_inline_query: Q) -> Self
    where
        T: Into<String>,
        Q: Into<String>,
    {
        Self::new(text, InlineKeyboardButtonKind::SwitchInlineQuery(switch_inline_query.into()))
    }

    /// Constructor for `InlineKeyboardButton` with
    /// [`SwitchInlineQueryCurrentChat`] kind.
    ///
    /// [`SwitchInlineQueryCurrentChat`]: InlineKeyboardButtonKind::SwitchInlineQueryCurrentChat
    pub fn switch_inline_query_current_chat<T, Q>(
        text: T,
        switch_inline_query_current_chat: Q,
    ) -> Self
    where
        T: Into<String>,
        Q: Into<String>,
    {
        Self::new(
            text,
            InlineKeyboardButtonKind::SwitchInlineQueryCurrentChat(
                switch_inline_query_current_chat.into(),
            ),
        )
    }

    /// Constructor for `InlineKeyboardButton` with
    /// [`CopyText`] kind.
    ///
    /// [`CopyText`]: InlineKeyboardButtonKind::CopyText
    pub fn copy_text_button<T>(text: T, copy_text_button: CopyTextButton) -> Self
    where
        T: Into<String>,
    {
        Self::new(text, InlineKeyboardButtonKind::CopyText(copy_text_button))
    }

    /// Constructor for `InlineKeyboardButton` with [`CallbackGame`] kind.
    ///
    /// [`CallbackGame`]: InlineKeyboardButtonKind::CallbackGame
    pub fn callback_game<T>(text: T, game: CallbackGame) -> Self
    where
        T: Into<String>,
    {
        Self::new(text, InlineKeyboardButtonKind::CallbackGame(game))
    }

    /// Constructor for `InlineKeyboardButton` with [`Pay`] kind.
    ///
    /// [`Pay`]: InlineKeyboardButtonKind::Pay
    pub fn pay<T>(text: T) -> Self
    where
        T: Into<String>,
    {
        Self::new(text, InlineKeyboardButtonKind::Pay(True))
    }
}

#[cfg(test)]
mod tests {
    use crate::types::DisabledButton;

    use super::*;

    #[test]
    fn disabled_button_deserializes_without_an_action() {
        let button: InlineKeyboardButton =
            serde_json::from_str(r#"{"text":"Not available","disabled":{}}"#).unwrap();

        assert_eq!(button.kind, InlineKeyboardButtonKind::Disabled(DisabledButton {}));
    }

    #[test]
    fn disabled_button_serializes_without_an_action() {
        let button = InlineKeyboardButton::new(
            "Not available",
            InlineKeyboardButtonKind::Disabled(DisabledButton {}),
        );

        assert_eq!(
            serde_json::to_value(button).unwrap(),
            serde_json::json!({"text": "Not available", "disabled": {}}),
        );
    }

    #[test]
    fn disabled_button_cannot_be_combined_with_an_action() {
        assert!(serde_json::from_str::<InlineKeyboardButton>(
            r#"{"text":"Not available","disabled":{},"callback_data":"available"}"#,
        )
        .is_err());
    }

    #[test]
    fn callback_button_serializes_as_before() {
        let button = InlineKeyboardButton::callback("Available", "available");

        assert_eq!(
            serde_json::to_value(button).unwrap(),
            serde_json::json!({"text": "Available", "callback_data": "available"}),
        );
    }

    #[test]
    fn unknown_button_can_be_saved_and_read_again() {
        let value =
            serde_json::json!({"text":"Future", "future_action":{"arg":42}, "style":"future"});
        let btn: InlineKeyboardButton = serde_json::from_value(value).unwrap();
        let kind =
            InlineKeyboardButtonKind::Unknown(serde_json::json!({"future_action":{"arg":42}}));
        assert_eq!(btn.kind, kind);
        assert_eq!(btn.style, Some(ButtonStyle::Unknown));
        let stored = serde_json::to_value(btn).unwrap();
        assert_eq!(stored, serde_json::json!({"text":"Future","future_action":{"arg":42}}));
        let restored: InlineKeyboardButton = serde_json::from_value(stored).unwrap();
        assert_eq!(restored.kind, kind);
    }
}
