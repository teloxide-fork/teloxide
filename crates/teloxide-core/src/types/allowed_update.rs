use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(with = "String"))]
#[serde(rename_all = "snake_case")]
pub enum AllowedUpdate {
    Message,
    GuestMessage,
    EditedMessage,
    ChannelPost,
    EditedChannelPost,
    BusinessConnection,
    BusinessMessage,
    EditedBusinessMessage,
    DeletedBusinessMessages,
    MessageReaction,
    MessageReactionCount,
    InlineQuery,
    ChosenInlineResult,
    CallbackQuery,
    ShippingQuery,
    PreCheckoutQuery,
    PurchasedPaidMedia,
    Poll,
    PollAnswer,
    MyChatMember,
    ChatMember,
    ChatJoinRequest,
    ChatBoost,
    RemovedChatBoost,
    ManagedBot,
    StoppedMessageGeneration,
    WidgetQuery,
    SharedWidgetQuery,
    Subscription,
}

#[cfg(test)]
mod tests {
    use super::AllowedUpdate;

    #[test]
    fn subscription_wire_name() {
        assert_eq!(
            serde_json::to_string(&AllowedUpdate::Subscription).unwrap(),
            "\"subscription\""
        );
        assert_eq!(
            serde_json::from_str::<AllowedUpdate>("\"subscription\"").unwrap(),
            AllowedUpdate::Subscription
        );
    }

    #[test]
    fn serializes_stopped_message_generation() {
        assert_eq!(
            serde_json::to_string(&AllowedUpdate::StoppedMessageGeneration).unwrap(),
            "\"stopped_message_generation\""
        );
    }
}
