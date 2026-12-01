use std::collections::HashSet;

use dptree::{
    description::{EventKind, InterestSet},
    HandlerDescription,
};
use teloxide_core::types::AllowedUpdate;

/// Handler description that is used by [`Dispatcher`].
///
/// [`Dispatcher`]: crate::dispatching::Dispatcher
#[derive(Debug, Clone)]
pub struct DpHandlerDescription {
    allowed: InterestSet<Kind>,
}

impl DpHandlerDescription {
    pub(crate) fn of(allowed: AllowedUpdate) -> Self {
        let mut set = HashSet::with_capacity(1);
        set.insert(Kind(allowed));
        Self { allowed: InterestSet::new_filter(set) }
    }

    pub(crate) fn allowed_updates(&self) -> Vec<AllowedUpdate> {
        self.allowed.observed.iter().map(|&Kind(x)| x).collect()
    }
}

impl HandlerDescription for DpHandlerDescription {
    fn entry() -> Self {
        Self { allowed: HandlerDescription::entry() }
    }

    fn user_defined() -> Self {
        Self { allowed: HandlerDescription::user_defined() }
    }

    fn merge_chain(&self, other: &Self) -> Self {
        Self { allowed: self.allowed.merge_chain(&other.allowed) }
    }

    fn merge_branch(&self, other: &Self) -> Self {
        Self { allowed: self.allowed.merge_branch(&other.allowed) }
    }
}

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
struct Kind(AllowedUpdate);

impl EventKind for Kind {
    fn full_set() -> HashSet<Self> {
        use AllowedUpdate::*;

        // NB: We need to specify all update kinds by hand, because telegram doesn't
        //     enable `ChatMember` by default:
        //
        //     > A JSON-serialized list of the update types you want your bot to
        //     > receive. For example, specify [“message”, “edited_channel_post”,
        //     > “callback_query”] to only receive updates of these types. See Update
        //     > for a complete list of available update types. Specify an empty list
        //     > to receive all update types except chat_member (default). If not
        //     > specified, the previous setting will be used.

        [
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
        ]
        .into_iter()
        .map(Kind)
        .collect()
    }

    fn empty_set() -> HashSet<Self> {
        HashSet::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{EventKind, Kind};
    use crate::{
        dispatching::{filter_ext::ALLOWED_UPDATE_KINDS, UpdateFilterExt},
        types::{AllowedUpdate, Update as CoreUpdate},
    };

    #[cfg(feature = "macros")]
    use crate::{
        self as teloxide, // fixup for the `BotCommands` macro
        dispatching::HandlerExt,
        types::{AllowedUpdate::*, Update},
        utils::command::BotCommands,
    };

    #[cfg(feature = "macros")]
    #[derive(BotCommands, Clone)]
    #[command(rename_rule = "lowercase")]
    enum Cmd {
        B,
    }

    // <https://github.com/teloxide/teloxide/discussions/648>
    #[test]
    #[cfg(feature = "macros")]
    fn discussion_648() {
        let h =
            dptree::entry().branch(Update::filter_my_chat_member().endpoint(|| async {})).branch(
                Update::filter_message()
                    .branch(dptree::entry().filter_command::<Cmd>().endpoint(|| async {}))
                    .endpoint(|| async {}),
            );

        let mut v = h.description().allowed_updates();

        // Hash set randomizes element order, so to compare we need to sort
        v.sort_by_key(|&a| a as u8);

        assert_eq!(v, [Message, MyChatMember])
    }

    #[test]
    #[ignore = "this test requires `macros` feature"]
    #[cfg(not(feature = "macros"))]
    fn discussion_648() {
        panic!("this test requires `macros` feature")
    }

    #[test]
    fn guest_message() {
        let handler = dptree::entry().branch(
            <CoreUpdate as UpdateFilterExt<()>>::filter_guest_message().endpoint(|| async {}),
        );
        let allowed_updates = handler.description().allowed_updates();

        assert_eq!(allowed_updates, [AllowedUpdate::GuestMessage]);
    }

    #[test]
    fn stopped_message_generation() {
        let handler = dptree::entry().branch(
            <CoreUpdate as UpdateFilterExt<()>>::filter_stopped_message_generation()
                .endpoint(|| async {}),
        );
        let allowed_updates = handler.description().allowed_updates();

        assert_eq!(allowed_updates, [AllowedUpdate::StoppedMessageGeneration]);
    }

    #[test]
    fn allowed_updates_full_set() {
        let expected: std::collections::HashSet<_> =
            ALLOWED_UPDATE_KINDS.iter().copied().map(Kind).collect();
        assert_eq!(expected.len(), ALLOWED_UPDATE_KINDS.len(), "duplicate update mapping");
        assert_eq!(Kind::full_set(), expected);
    }
}
