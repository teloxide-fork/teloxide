//! Additions to [`Bot`].
//!
//! [`Bot`]: crate::Bot
use std::future::Future;

use futures::stream::{self, Stream, TryStreamExt};
use teloxide_core::requests::HasPayload as _;

use crate::{prelude::*, types::*};

/// Syntax sugar for [`Message`] manipulations.
///
/// [`Message`]: crate::types::Message
pub trait BotMessagesExt: Requester {
    /// This function is the same as [`Bot::forward_message`],
    /// but can take in [`Message`] to forward it.
    ///
    /// [`Bot::forward_message`]: crate::Bot::forward_message
    /// [`Message`]: crate::types::Message
    fn forward<C>(&self, to_chat_id: C, message: &Message) -> Self::ForwardMessage
    where
        C: Into<Recipient>;

    /// This function is the same as [`Bot::edit_message_live_location`],
    /// but can take in [`Message`] to edit it.
    ///
    /// [`Bot::edit_message_live_location`]: crate::Bot::edit_message_live_location
    /// [`Message`]: crate::types::Message
    fn edit_live_location(
        &self,
        message: &Message,
        latitude: f64,
        longitude: f64,
    ) -> Self::EditMessageLiveLocation;

    /// This function is the same as [`Bot::stop_message_live_location`],
    /// but can take in [`Message`] to stop the live location in it.
    ///
    /// [`Bot::stop_message_live_location`]: crate::Bot::stop_message_live_location
    /// [`Message`]: crate::types::Message
    fn stop_live_location(&self, message: &Message) -> Self::StopMessageLiveLocation;

    /// This function is the same as [`Bot::set_message_reaction`],
    /// but can take in [`Message`] to set a reaction on it.
    ///
    /// [`Bot::set_message_reaction`]: crate::Bot::set_message_reaction
    /// [`Message`]: crate::types::Message
    fn set_reaction(&self, message: &Message) -> Self::SetMessageReaction;

    /// This function is the same as [`Bot::pin_chat_message`],
    /// but can take in [`Message`] to pin it.
    ///
    /// [`Bot::pin_chat_message`]: crate::Bot::pin_chat_message
    /// [`Message`]: crate::types::Message
    fn pin(&self, message: &Message) -> Self::PinChatMessage;

    /// This function is the same as [`Bot::unpin_chat_message`],
    /// but can take in [`Message`] to unpin it.
    ///
    /// [`Bot::unpin_chat_message`]: crate::Bot::unpin_chat_message
    /// [`Message`]: crate::types::Message
    fn unpin(&self, message: &Message) -> Self::UnpinChatMessage;

    /// This function is the same as [`Bot::edit_message_text`],
    /// but can take in [`Message`] to edit it.
    ///
    /// [`Bot::edit_message_text`]: crate::Bot::edit_message_text
    /// [`Message`]: crate::types::Message
    fn edit_text<T>(&self, message: &Message, text: T) -> Self::EditMessageText
    where
        T: Into<String>;

    /// This function is the same as [`Bot::edit_message_caption`],
    /// but can take in [`Message`] to edit it.
    ///
    /// [`Bot::edit_message_caption`]: crate::Bot::edit_message_caption
    /// [`Message`]: crate::types::Message
    fn edit_caption(&self, message: &Message) -> Self::EditMessageCaption;

    /// This function is the same as [`Bot::edit_message_media`],
    /// but can take in [`Message`] to edit it.
    ///
    /// [`Bot::edit_message_media`]: crate::Bot::edit_message_media
    /// [`Message`]: crate::types::Message
    fn edit_media(&self, message: &Message, media: InputMedia) -> Self::EditMessageMedia;

    /// This function is the same as [`Bot::edit_message_reply_markup`],
    /// but can take in [`Message`] to edit it.
    ///
    /// [`Bot::edit_message_reply_markup`]: crate::Bot::edit_message_reply_markup
    /// [`Message`]: crate::types::Message
    fn edit_reply_markup(&self, message: &Message) -> Self::EditMessageReplyMarkup;

    /// This function is the same as [`Bot::stop_poll`],
    /// but can take in [`Message`] to stop the poll in it.
    ///
    /// [`Bot::stop_poll`]: crate::Bot::stop_poll
    /// [`Message`]: crate::types::Message
    fn stop_poll_message(&self, message: &Message) -> Self::StopPoll;

    /// This function is the same as [`Bot::delete_message`],
    /// but can take in [`Message`] to delete it.
    ///
    /// [`Bot::delete_message`]: crate::Bot::delete_message
    /// [`Message`]: crate::types::Message
    fn delete(&self, message: &Message) -> Self::DeleteMessage;

    /// This function is the same as [`Bot::copy_message`],
    /// but can take in [`Message`] to copy it.
    ///
    /// [`Bot::copy_messages`]: crate::Bot::copy_message
    /// [`Message`]: crate::types::Message
    fn copy<C>(&self, to_chat_id: C, message: &Message) -> Self::CopyMessage
    where
        C: Into<Recipient>;

    /// Streams transactions in chronological order. Stops at an empty page or
    /// after yielding the first request error.
    fn iter_star_transactions(&self) -> impl Stream<Item = Result<StarTransaction, Self::Err>>;
}

fn business_connection_id(message: &Message) -> Option<BusinessConnectionId> {
    match &message.kind {
        MessageKind::Common(message) => message.business_connection_id.clone(),
        _ => None,
    }
}

impl<R> BotMessagesExt for R
where
    R: Requester,
{
    fn forward<C>(&self, to_chat_id: C, message: &Message) -> Self::ForwardMessage
    where
        C: Into<Recipient>,
    {
        self.forward_message(to_chat_id, message.chat.id, message.id)
    }

    fn edit_live_location(
        &self,
        message: &Message,
        latitude: f64,
        longitude: f64,
    ) -> Self::EditMessageLiveLocation {
        let mut request =
            self.edit_message_live_location(message.chat.id, message.id, latitude, longitude);
        request.payload_mut().business_connection_id = business_connection_id(message);
        request
    }

    fn stop_live_location(&self, message: &Message) -> Self::StopMessageLiveLocation {
        let mut request = self.stop_message_live_location(message.chat.id, message.id);
        request.payload_mut().business_connection_id = business_connection_id(message);
        request
    }

    fn set_reaction(&self, message: &Message) -> Self::SetMessageReaction {
        self.set_message_reaction(message.chat.id, message.id)
    }

    fn pin(&self, message: &Message) -> Self::PinChatMessage {
        let mut request = self.pin_chat_message(message.chat.id, message.id);
        request.payload_mut().business_connection_id = business_connection_id(message);
        request
    }

    fn unpin(&self, message: &Message) -> Self::UnpinChatMessage {
        let mut request = self.unpin_chat_message(message.chat.id).message_id(message.id);
        request.payload_mut().business_connection_id = business_connection_id(message);
        request
    }

    fn edit_text<T>(&self, message: &Message, text: T) -> Self::EditMessageText
    where
        T: Into<String>,
    {
        let mut request = self.edit_message_text(message.chat.id, message.id).text(text);
        request.payload_mut().business_connection_id = business_connection_id(message);
        request
    }

    fn edit_caption(&self, message: &Message) -> Self::EditMessageCaption {
        let mut request = self.edit_message_caption(message.chat.id, message.id);
        request.payload_mut().business_connection_id = business_connection_id(message);
        request
    }

    fn edit_media(&self, message: &Message, media: InputMedia) -> Self::EditMessageMedia {
        let mut request = self.edit_message_media(message.chat.id, message.id, media);
        request.payload_mut().business_connection_id = business_connection_id(message);
        request
    }

    fn edit_reply_markup(&self, message: &Message) -> Self::EditMessageReplyMarkup {
        let mut request = self.edit_message_reply_markup(message.chat.id, message.id);
        request.payload_mut().business_connection_id = business_connection_id(message);
        request
    }

    fn stop_poll_message(&self, message: &Message) -> Self::StopPoll {
        let mut request = self.stop_poll(message.chat.id, message.id);
        request.payload_mut().business_connection_id = business_connection_id(message);
        request
    }

    fn delete(&self, message: &Message) -> Self::DeleteMessage {
        self.delete_message(message.chat.id, message.id)
    }

    fn copy<C>(&self, to_chat_id: C, message: &Message) -> Self::CopyMessage
    where
        C: Into<Recipient>,
    {
        self.copy_message(to_chat_id, message.chat.id, message.id)
    }

    fn iter_star_transactions(&self) -> impl Stream<Item = Result<StarTransaction, Self::Err>> {
        paginate_star_transactions(|offset| self.get_star_transactions().offset(offset).send())
    }
}

fn paginate_star_transactions<E, F>(
    mut page: impl FnMut(u32) -> F,
) -> impl Stream<Item = Result<StarTransaction, E>>
where
    F: Future<Output = Result<StarTransactions, E>>,
{
    stream::try_unfold(0, move |offset| {
        let page = page(offset);
        async move {
            let transactions = page.await?.transactions;
            if transactions.is_empty() {
                return Ok(None);
            }
            let next = offset + transactions.len() as u32;
            Ok(Some((stream::iter(transactions.into_iter().map(Ok)), next)))
        }
    })
    .try_flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::StreamExt;
    use serde_json::{from_value, json};

    #[test]
    fn business_message_helpers_preserve_connection_in_payloads() {
        let bot = Bot::new("TOKEN");
        let mut data =
            json!({"message_id":1, "date":1, "chat":{"id":42,"type":"private"}, "text":"hi"});
        for connection in [None, Some("business:42")] {
            if let Some(connection) = connection {
                data["business_connection_id"] = json!(connection);
            }
            let message: Message = from_value(data.clone()).unwrap();
            let expected = connection.map(|id| BusinessConnectionId(id.into()));
            macro_rules! assert_payloads {
                ($($request:expr),+ $(,)?) => { $(
                    assert_eq!($request.payload_ref().business_connection_id, expected);
                )+ };
            }
            assert_payloads![
                bot.edit_live_location(&message, 0.0, 0.0),
                bot.stop_live_location(&message),
                bot.pin(&message),
                bot.unpin(&message),
                bot.edit_text(&message, "updated"),
                bot.edit_caption(&message),
                bot.edit_media(
                    &message,
                    InputMedia::Photo(InputMediaPhoto::new(InputFile::file_id("photo".into())))
                ),
                bot.edit_reply_markup(&message),
                bot.stop_poll_message(&message),
            ];
        }
    }

    fn page(count: usize) -> StarTransactions {
        let transaction: StarTransaction =
            from_value(json!({"id":"1", "amount":10, "date":1})).unwrap();
        StarTransactions { transactions: vec![transaction; count] }
    }

    #[tokio::test]
    async fn star_transactions_use_page_lengths_and_stop_on_empty() {
        let mut offsets = Vec::new();
        let transactions = paginate_star_transactions(|offset| {
            offsets.push(offset);
            std::future::ready(Ok::<_, ()>(page(match offset {
                0 => 2,
                2 => 1,
                3 => 0,
                _ => panic!("unexpected offset {offset}"),
            })))
        })
        .try_collect::<Vec<_>>()
        .await
        .unwrap();
        assert_eq!(offsets, [0, 2, 3]);
        assert_eq!(transactions.len(), 3);
    }

    #[tokio::test]
    async fn star_transactions_yield_request_errors() {
        let mut offsets = Vec::new();
        let transactions = paginate_star_transactions(|offset| {
            offsets.push(offset);
            std::future::ready(match offset {
                0 => Ok(page(1)),
                1 => Err("request failed"),
                _ => panic!("unexpected offset {offset}"),
            })
        })
        .collect::<Vec<_>>()
        .await;
        assert_eq!(offsets, [0, 1]);
        assert_eq!(transactions, [Ok(page(1).transactions.remove(0)), Err("request failed")]);
    }
}
