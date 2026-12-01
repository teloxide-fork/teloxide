use url::Url;

use crate::{
    payloads,
    prelude::Requester,
    requests::{JsonRequest, MultipartRequest},
    types::{
        AcceptedGiftTypes, BotCommand, BusinessConnectionId, CallbackQueryId, ChatId,
        ChatJoinRequestQueryResult, ChatPermissions, CustomEmojiId, FileId, GiftId, InlineQueryId,
        InlineQueryResult, InputChecklist, InputFile, InputGroupMedia, InputMedia, InputPaidMedia,
        InputPollOption, InputProfilePhoto, InputRichMessage, InputSticker, InputStoryContent,
        KeyboardButton, LabeledPrice, MessageId, OwnedGiftId, PreCheckoutQueryId, Recipient,
        Seconds, ShippingQueryId, StickerFormat, StoryId, TelegramTransactionId, ThreadId, UserId,
        WidgetId, WidgetQueryId,
    },
    Bot,
};

impl Requester for Bot {
    type Err = crate::errors::RequestError;

    type GetUpdates = JsonRequest<payloads::GetUpdates>;

    fn get_updates(&self) -> Self::GetUpdates {
        Self::GetUpdates::new(self.clone(), payloads::GetUpdates::new())
    }

    type SetWebhook = MultipartRequest<payloads::SetWebhook>;

    fn set_webhook(&self, url: Url) -> Self::SetWebhook {
        Self::SetWebhook::new(self.clone(), payloads::SetWebhook::new(url))
    }

    type DeleteWebhook = JsonRequest<payloads::DeleteWebhook>;

    fn delete_webhook(&self) -> Self::DeleteWebhook {
        Self::DeleteWebhook::new(self.clone(), payloads::DeleteWebhook::new())
    }

    type GetWebhookInfo = JsonRequest<payloads::GetWebhookInfo>;

    fn get_webhook_info(&self) -> Self::GetWebhookInfo {
        Self::GetWebhookInfo::new(self.clone(), payloads::GetWebhookInfo::new())
    }

    type SendWidget = JsonRequest<payloads::SendWidget>;

    fn send_widget<C, H>(&self, chat_id: C, html: H) -> Self::SendWidget
    where
        C: Into<Recipient>,
        H: Into<String>,
    {
        Self::SendWidget::new(self.clone(), payloads::SendWidget::new(chat_id, html))
    }

    type SendSharedWidget = JsonRequest<payloads::SendSharedWidget>;

    fn send_shared_widget<C>(&self, chat_id: C, widget_id: WidgetId) -> Self::SendSharedWidget
    where
        C: Into<Recipient>,
    {
        Self::SendSharedWidget::new(
            self.clone(),
            payloads::SendSharedWidget::new(chat_id, widget_id),
        )
    }

    type GetChatShareThemeBackdrops = JsonRequest<payloads::GetChatShareThemeBackdrops>;

    fn get_chat_share_theme_backdrops(&self) -> Self::GetChatShareThemeBackdrops {
        Self::GetChatShareThemeBackdrops::new(
            self.clone(),
            payloads::GetChatShareThemeBackdrops::new(),
        )
    }

    type AnswerWidgetQuery = JsonRequest<payloads::AnswerWidgetQuery>;

    fn answer_widget_query(&self, widget_query_id: WidgetQueryId) -> Self::AnswerWidgetQuery {
        Self::AnswerWidgetQuery::new(
            self.clone(),
            payloads::AnswerWidgetQuery::new(widget_query_id),
        )
    }

    type GetUniqueGift = JsonRequest<payloads::GetUniqueGift>;

    fn get_unique_gift<N>(&self, name: N) -> Self::GetUniqueGift
    where
        N: Into<String>,
    {
        Self::GetUniqueGift::new(self.clone(), payloads::GetUniqueGift::new(name))
    }

    type DeleteBusinessAccountGift = JsonRequest<payloads::DeleteBusinessAccountGift>;

    fn delete_business_account_gift(
        &self,
        business_connection_id: BusinessConnectionId,
        owned_gift_id: OwnedGiftId,
    ) -> Self::DeleteBusinessAccountGift {
        Self::DeleteBusinessAccountGift::new(
            self.clone(),
            payloads::DeleteBusinessAccountGift::new(business_connection_id, owned_gift_id),
        )
    }

    type EditMessageWidgetData = JsonRequest<payloads::EditMessageWidgetData>;

    fn edit_message_widget_data<C>(
        &self,
        chat_id: C,
        message_id: MessageId,
    ) -> Self::EditMessageWidgetData
    where
        C: Into<Recipient>,
    {
        Self::EditMessageWidgetData::new(
            self.clone(),
            payloads::EditMessageWidgetData::new(chat_id, message_id),
        )
    }

    type EditMessageWidgetDataInline = JsonRequest<payloads::EditMessageWidgetDataInline>;

    fn edit_message_widget_data_inline<I>(
        &self,
        inline_message_id: I,
    ) -> Self::EditMessageWidgetDataInline
    where
        I: Into<String>,
    {
        Self::EditMessageWidgetDataInline::new(
            self.clone(),
            payloads::EditMessageWidgetDataInline::new(inline_message_id),
        )
    }

    type EditSharedWidgetData = JsonRequest<payloads::EditSharedWidgetData>;

    fn edit_shared_widget_data<P>(
        &self,
        widget_id: WidgetId,
        public_data: P,
    ) -> Self::EditSharedWidgetData
    where
        P: Into<String>,
    {
        Self::EditSharedWidgetData::new(
            self.clone(),
            payloads::EditSharedWidgetData::new(widget_id, public_data),
        )
    }

    type GetMe = JsonRequest<payloads::GetMe>;

    fn get_me(&self) -> Self::GetMe {
        Self::GetMe::new(self.clone(), payloads::GetMe::new())
    }

    type SendMessage = JsonRequest<payloads::SendMessage>;

    fn send_message<T>(&self, text: T) -> Self::SendMessage
    where
        T: Into<String>,
    {
        Self::SendMessage::new(self.clone(), payloads::SendMessage::new(text))
    }

    type SendMessageDraft = JsonRequest<payloads::SendMessageDraft>;

    fn send_message_draft<C>(&self, chat_id: C, draft_id: i64) -> Self::SendMessageDraft
    where
        C: Into<ChatId>,
    {
        Self::SendMessageDraft::new(
            self.clone(),
            payloads::SendMessageDraft::new(chat_id, draft_id),
        )
    }

    type SendRichMessage = MultipartRequest<payloads::SendRichMessage>;

    fn send_rich_message(&self, rich_message: InputRichMessage) -> Self::SendRichMessage {
        Self::SendRichMessage::new(self.clone(), payloads::SendRichMessage::new(rich_message))
    }

    type SendRichMessageDraft = MultipartRequest<payloads::SendRichMessageDraft>;

    fn send_rich_message_draft<C>(
        &self,
        chat_id: C,
        draft_id: i64,
        rich_message: InputRichMessage,
    ) -> Self::SendRichMessageDraft
    where
        C: Into<ChatId>,
    {
        Self::SendRichMessageDraft::new(
            self.clone(),
            payloads::SendRichMessageDraft::new(chat_id, draft_id, rich_message),
        )
    }

    type ForwardMessage = JsonRequest<payloads::ForwardMessage>;

    fn forward_message<C, F>(
        &self,
        chat_id: C,
        from_chat_id: F,
        message_id: MessageId,
    ) -> Self::ForwardMessage
    where
        C: Into<Recipient>,
        F: Into<Recipient>,
    {
        Self::ForwardMessage::new(
            self.clone(),
            payloads::ForwardMessage::new(chat_id, from_chat_id, message_id),
        )
    }

    type ForwardMessages = JsonRequest<payloads::ForwardMessages>;
    fn forward_messages<C, F, M>(
        &self,
        chat_id: C,
        from_chat_id: F,
        message_ids: M,
    ) -> Self::ForwardMessages
    where
        C: Into<Recipient>,
        F: Into<Recipient>,
        M: IntoIterator<Item = MessageId>,
    {
        Self::ForwardMessages::new(
            self.clone(),
            payloads::ForwardMessages::new(chat_id, from_chat_id, message_ids),
        )
    }

    type SendPhoto = MultipartRequest<payloads::SendPhoto>;

    fn send_photo(&self, photo: InputFile) -> Self::SendPhoto {
        Self::SendPhoto::new(self.clone(), payloads::SendPhoto::new(photo))
    }

    type SendLivePhoto = MultipartRequest<payloads::SendLivePhoto>;

    fn send_live_photo(&self, live_photo: InputFile, photo: InputFile) -> Self::SendLivePhoto {
        Self::SendLivePhoto::new(self.clone(), payloads::SendLivePhoto::new(live_photo, photo))
    }

    type SendAudio = MultipartRequest<payloads::SendAudio>;

    fn send_audio(&self, audio: InputFile) -> Self::SendAudio {
        Self::SendAudio::new(self.clone(), payloads::SendAudio::new(audio))
    }

    type SendDocument = MultipartRequest<payloads::SendDocument>;

    fn send_document(&self, document: InputFile) -> Self::SendDocument {
        Self::SendDocument::new(self.clone(), payloads::SendDocument::new(document))
    }

    type SendVideo = MultipartRequest<payloads::SendVideo>;

    fn send_video(&self, video: InputFile) -> Self::SendVideo {
        Self::SendVideo::new(self.clone(), payloads::SendVideo::new(video))
    }

    type SendAnimation = MultipartRequest<payloads::SendAnimation>;

    fn send_animation(&self, animation: InputFile) -> Self::SendAnimation {
        Self::SendAnimation::new(self.clone(), payloads::SendAnimation::new(animation))
    }

    type SendVoice = MultipartRequest<payloads::SendVoice>;

    fn send_voice(&self, voice: InputFile) -> Self::SendVoice {
        Self::SendVoice::new(self.clone(), payloads::SendVoice::new(voice))
    }

    type SendVideoNote = MultipartRequest<payloads::SendVideoNote>;

    fn send_video_note(&self, video_note: InputFile) -> Self::SendVideoNote {
        Self::SendVideoNote::new(self.clone(), payloads::SendVideoNote::new(video_note))
    }

    type SendPaidMedia = MultipartRequest<payloads::SendPaidMedia>;

    fn send_paid_media<C, M>(&self, chat_id: C, star_count: u64, media: M) -> Self::SendPaidMedia
    where
        C: Into<Recipient>,
        M: IntoIterator<Item = InputPaidMedia>,
    {
        Self::SendPaidMedia::new(
            self.clone(),
            payloads::SendPaidMedia::new(chat_id, star_count, media),
        )
    }

    type SendMediaGroup = MultipartRequest<payloads::SendMediaGroup>;

    fn send_media_group<C, M>(&self, chat_id: C, media: M) -> Self::SendMediaGroup
    where
        C: Into<Recipient>,
        M: IntoIterator<Item = InputGroupMedia>,
    {
        Self::SendMediaGroup::new(self.clone(), payloads::SendMediaGroup::new(chat_id, media))
    }

    type SendLocation = JsonRequest<payloads::SendLocation>;

    fn send_location(&self, latitude: f64, longitude: f64) -> Self::SendLocation {
        Self::SendLocation::new(self.clone(), payloads::SendLocation::new(latitude, longitude))
    }

    type EditMessageLiveLocation = JsonRequest<payloads::EditMessageLiveLocation>;

    fn edit_message_live_location<C>(
        &self,
        chat_id: C,
        message_id: MessageId,
        latitude: f64,
        longitude: f64,
    ) -> Self::EditMessageLiveLocation
    where
        C: Into<Recipient>,
    {
        Self::EditMessageLiveLocation::new(
            self.clone(),
            payloads::EditMessageLiveLocation::new(chat_id, message_id, latitude, longitude),
        )
    }

    type EditMessageLiveLocationInline = JsonRequest<payloads::EditMessageLiveLocationInline>;

    fn edit_message_live_location_inline<I>(
        &self,
        inline_message_id: I,
        latitude: f64,
        longitude: f64,
    ) -> Self::EditMessageLiveLocationInline
    where
        I: Into<String>,
    {
        Self::EditMessageLiveLocationInline::new(
            self.clone(),
            payloads::EditMessageLiveLocationInline::new(inline_message_id, latitude, longitude),
        )
    }

    type StopMessageLiveLocation = JsonRequest<payloads::StopMessageLiveLocation>;

    fn stop_message_live_location<C>(
        &self,
        chat_id: C,
        message_id: MessageId,
    ) -> Self::StopMessageLiveLocation
    where
        C: Into<Recipient>,
    {
        Self::StopMessageLiveLocation::new(
            self.clone(),
            payloads::StopMessageLiveLocation::new(chat_id, message_id),
        )
    }

    type StopMessageLiveLocationInline = JsonRequest<payloads::StopMessageLiveLocationInline>;

    fn stop_message_live_location_inline<I>(
        &self,
        inline_message_id: I,
    ) -> Self::StopMessageLiveLocationInline
    where
        I: Into<String>,
    {
        Self::StopMessageLiveLocationInline::new(
            self.clone(),
            payloads::StopMessageLiveLocationInline::new(inline_message_id),
        )
    }

    type EditMessageChecklist = JsonRequest<payloads::EditMessageChecklist>;

    fn edit_message_checklist<C>(
        &self,
        business_connection_id: BusinessConnectionId,
        chat_id: C,
        message_id: MessageId,
        checklist: InputChecklist,
    ) -> Self::EditMessageChecklist
    where
        C: Into<ChatId>,
    {
        Self::EditMessageChecklist::new(
            self.clone(),
            payloads::EditMessageChecklist::new(
                business_connection_id,
                chat_id,
                message_id,
                checklist,
            ),
        )
    }

    type SendVenue = JsonRequest<payloads::SendVenue>;

    fn send_venue<T, A>(
        &self,
        latitude: f64,
        longitude: f64,
        title: T,
        address: A,
    ) -> Self::SendVenue
    where
        T: Into<String>,
        A: Into<String>,
    {
        Self::SendVenue::new(
            self.clone(),
            payloads::SendVenue::new(latitude, longitude, title, address),
        )
    }

    type SendContact = JsonRequest<payloads::SendContact>;

    fn send_contact<P, F>(&self, phone_number: P, first_name: F) -> Self::SendContact
    where
        P: Into<String>,
        F: Into<String>,
    {
        Self::SendContact::new(self.clone(), payloads::SendContact::new(phone_number, first_name))
    }

    type SendPoll = MultipartRequest<payloads::SendPoll>;

    fn send_poll<C, Q, O>(&self, chat_id: C, question: Q, options: O) -> Self::SendPoll
    where
        C: Into<Recipient>,
        Q: Into<String>,
        O: IntoIterator<Item = InputPollOption>,
    {
        Self::SendPoll::new(self.clone(), payloads::SendPoll::new(chat_id, question, options))
    }

    type SendChecklist = JsonRequest<payloads::SendChecklist>;

    fn send_checklist<C>(
        &self,
        business_connection_id: BusinessConnectionId,
        chat_id: C,
        checklist: InputChecklist,
    ) -> Self::SendChecklist
    where
        C: Into<ChatId>,
    {
        Self::SendChecklist::new(
            self.clone(),
            payloads::SendChecklist::new(business_connection_id, chat_id, checklist),
        )
    }

    type SendDice = JsonRequest<payloads::SendDice>;

    fn send_dice<C>(&self, chat_id: C) -> Self::SendDice
    where
        C: Into<Recipient>,
    {
        Self::SendDice::new(self.clone(), payloads::SendDice::new(chat_id))
    }

    type SendChatAction = JsonRequest<payloads::SendChatAction>;

    fn send_chat_action<C>(
        &self,
        chat_id: C,
        action: crate::types::ChatAction,
    ) -> Self::SendChatAction
    where
        C: Into<Recipient>,
    {
        Self::SendChatAction::new(self.clone(), payloads::SendChatAction::new(chat_id, action))
    }

    type SetMessageReaction = JsonRequest<payloads::SetMessageReaction>;

    fn set_message_reaction<C>(&self, chat_id: C, message_id: MessageId) -> Self::SetMessageReaction
    where
        C: Into<Recipient>,
    {
        Self::SetMessageReaction::new(
            self.clone(),
            payloads::SetMessageReaction::new(chat_id, message_id),
        )
    }

    type GetUserProfilePhotos = JsonRequest<payloads::GetUserProfilePhotos>;

    fn get_user_profile_photos(&self, user_id: UserId) -> Self::GetUserProfilePhotos {
        Self::GetUserProfilePhotos::new(self.clone(), payloads::GetUserProfilePhotos::new(user_id))
    }

    type SetUserEmojiStatus = JsonRequest<payloads::SetUserEmojiStatus>;

    fn set_user_emoji_status(&self, user_id: UserId) -> Self::SetUserEmojiStatus {
        Self::SetUserEmojiStatus::new(self.clone(), payloads::SetUserEmojiStatus::new(user_id))
    }

    type GetFile = JsonRequest<payloads::GetFile>;

    fn get_file(&self, file_id: FileId) -> Self::GetFile {
        Self::GetFile::new(self.clone(), payloads::GetFile::new(file_id))
    }

    type KickChatMember = JsonRequest<payloads::KickChatMember>;

    fn kick_chat_member<C>(&self, chat_id: C, user_id: UserId) -> Self::KickChatMember
    where
        C: Into<Recipient>,
    {
        Self::KickChatMember::new(self.clone(), payloads::KickChatMember::new(chat_id, user_id))
    }

    type BanChatMember = JsonRequest<payloads::BanChatMember>;

    fn ban_chat_member<C>(&self, chat_id: C, user_id: UserId) -> Self::BanChatMember
    where
        C: Into<Recipient>,
    {
        Self::BanChatMember::new(self.clone(), payloads::BanChatMember::new(chat_id, user_id))
    }

    type UnbanChatMember = JsonRequest<payloads::UnbanChatMember>;

    fn unban_chat_member<C>(&self, chat_id: C, user_id: UserId) -> Self::UnbanChatMember
    where
        C: Into<Recipient>,
    {
        Self::UnbanChatMember::new(self.clone(), payloads::UnbanChatMember::new(chat_id, user_id))
    }

    type RestrictChatMember = JsonRequest<payloads::RestrictChatMember>;

    fn restrict_chat_member<C>(
        &self,
        chat_id: C,
        user_id: UserId,
        permissions: ChatPermissions,
    ) -> Self::RestrictChatMember
    where
        C: Into<Recipient>,
    {
        Self::RestrictChatMember::new(
            self.clone(),
            payloads::RestrictChatMember::new(chat_id, user_id, permissions),
        )
    }

    type PromoteChatMember = JsonRequest<payloads::PromoteChatMember>;

    fn promote_chat_member<C>(&self, chat_id: C, user_id: UserId) -> Self::PromoteChatMember
    where
        C: Into<Recipient>,
    {
        Self::PromoteChatMember::new(
            self.clone(),
            payloads::PromoteChatMember::new(chat_id, user_id),
        )
    }

    type SetChatAdministratorCustomTitle = JsonRequest<payloads::SetChatAdministratorCustomTitle>;

    fn set_chat_administrator_custom_title<Ch, Cu>(
        &self,
        chat_id: Ch,
        user_id: UserId,
        custom_title: Cu,
    ) -> Self::SetChatAdministratorCustomTitle
    where
        Ch: Into<Recipient>,
        Cu: Into<String>,
    {
        Self::SetChatAdministratorCustomTitle::new(
            self.clone(),
            payloads::SetChatAdministratorCustomTitle::new(chat_id, user_id, custom_title),
        )
    }

    type SetChatMemberTag = JsonRequest<payloads::SetChatMemberTag>;

    fn set_chat_member_tag<C>(&self, chat_id: C, user_id: UserId) -> Self::SetChatMemberTag
    where
        C: Into<Recipient>,
    {
        Self::SetChatMemberTag::new(self.clone(), payloads::SetChatMemberTag::new(chat_id, user_id))
    }

    type BanChatSenderChat = JsonRequest<payloads::BanChatSenderChat>;

    fn ban_chat_sender_chat<C, S>(&self, chat_id: C, sender_chat_id: S) -> Self::BanChatSenderChat
    where
        C: Into<Recipient>,
        S: Into<ChatId>,
    {
        Self::BanChatSenderChat::new(
            self.clone(),
            payloads::BanChatSenderChat::new(chat_id, sender_chat_id),
        )
    }

    type UnbanChatSenderChat = JsonRequest<payloads::UnbanChatSenderChat>;

    fn unban_chat_sender_chat<C, S>(
        &self,
        chat_id: C,
        sender_chat_id: S,
    ) -> Self::UnbanChatSenderChat
    where
        C: Into<Recipient>,
        S: Into<ChatId>,
    {
        Self::UnbanChatSenderChat::new(
            self.clone(),
            payloads::UnbanChatSenderChat::new(chat_id, sender_chat_id),
        )
    }

    type SetChatPermissions = JsonRequest<payloads::SetChatPermissions>;

    fn set_chat_permissions<C>(
        &self,
        chat_id: C,
        permissions: ChatPermissions,
    ) -> Self::SetChatPermissions
    where
        C: Into<Recipient>,
    {
        Self::SetChatPermissions::new(
            self.clone(),
            payloads::SetChatPermissions::new(chat_id, permissions),
        )
    }

    type ExportChatInviteLink = JsonRequest<payloads::ExportChatInviteLink>;

    fn export_chat_invite_link<C>(&self, chat_id: C) -> Self::ExportChatInviteLink
    where
        C: Into<Recipient>,
    {
        Self::ExportChatInviteLink::new(self.clone(), payloads::ExportChatInviteLink::new(chat_id))
    }

    type CreateChatInviteLink = JsonRequest<payloads::CreateChatInviteLink>;

    fn create_chat_invite_link<C>(&self, chat_id: C) -> Self::CreateChatInviteLink
    where
        C: Into<Recipient>,
    {
        Self::CreateChatInviteLink::new(self.clone(), payloads::CreateChatInviteLink::new(chat_id))
    }

    type EditChatInviteLink = JsonRequest<payloads::EditChatInviteLink>;

    fn edit_chat_invite_link<C, I>(&self, chat_id: C, invite_link: I) -> Self::EditChatInviteLink
    where
        C: Into<Recipient>,
        I: Into<String>,
    {
        Self::EditChatInviteLink::new(
            self.clone(),
            payloads::EditChatInviteLink::new(chat_id, invite_link),
        )
    }

    type CreateChatSubscriptionInviteLink = JsonRequest<payloads::CreateChatSubscriptionInviteLink>;

    fn create_chat_subscription_invite_link<C>(
        &self,
        chat_id: C,
        subscription_period: Seconds,
        subscription_price: u32,
    ) -> Self::CreateChatSubscriptionInviteLink
    where
        C: Into<Recipient>,
    {
        Self::CreateChatSubscriptionInviteLink::new(
            self.clone(),
            payloads::CreateChatSubscriptionInviteLink::new(
                chat_id,
                subscription_period,
                subscription_price,
            ),
        )
    }

    type EditChatSubscriptionInviteLink = JsonRequest<payloads::EditChatSubscriptionInviteLink>;

    fn edit_chat_subscription_invite_link<C, I>(
        &self,
        chat_id: C,
        invite_link: I,
    ) -> Self::EditChatSubscriptionInviteLink
    where
        C: Into<Recipient>,
        I: Into<String>,
    {
        Self::EditChatSubscriptionInviteLink::new(
            self.clone(),
            payloads::EditChatSubscriptionInviteLink::new(chat_id, invite_link),
        )
    }

    type RevokeChatInviteLink = JsonRequest<payloads::RevokeChatInviteLink>;

    fn revoke_chat_invite_link<C, I>(
        &self,
        chat_id: C,
        invite_link: I,
    ) -> Self::RevokeChatInviteLink
    where
        C: Into<Recipient>,
        I: Into<String>,
    {
        Self::RevokeChatInviteLink::new(
            self.clone(),
            payloads::RevokeChatInviteLink::new(chat_id, invite_link),
        )
    }

    type ApproveChatJoinRequest = JsonRequest<payloads::ApproveChatJoinRequest>;

    fn approve_chat_join_request<C>(
        &self,
        chat_id: C,
        user_id: UserId,
    ) -> Self::ApproveChatJoinRequest
    where
        C: Into<Recipient>,
    {
        Self::ApproveChatJoinRequest::new(
            self.clone(),
            payloads::ApproveChatJoinRequest::new(chat_id, user_id),
        )
    }

    type DeclineChatJoinRequest = JsonRequest<payloads::DeclineChatJoinRequest>;

    fn decline_chat_join_request<C>(
        &self,
        chat_id: C,
        user_id: UserId,
    ) -> Self::DeclineChatJoinRequest
    where
        C: Into<Recipient>,
    {
        Self::DeclineChatJoinRequest::new(
            self.clone(),
            payloads::DeclineChatJoinRequest::new(chat_id, user_id),
        )
    }

    type AnswerChatJoinRequestQuery = JsonRequest<payloads::AnswerChatJoinRequestQuery>;

    fn answer_chat_join_request_query<C>(
        &self,
        chat_join_request_query_id: C,
        result: ChatJoinRequestQueryResult,
    ) -> Self::AnswerChatJoinRequestQuery
    where
        C: Into<String>,
    {
        Self::AnswerChatJoinRequestQuery::new(
            self.clone(),
            payloads::AnswerChatJoinRequestQuery::new(chat_join_request_query_id, result),
        )
    }

    type SendChatJoinRequestWebApp = JsonRequest<payloads::SendChatJoinRequestWebApp>;

    fn send_chat_join_request_web_app<C, W>(
        &self,
        chat_join_request_query_id: C,
        web_app_url: W,
    ) -> Self::SendChatJoinRequestWebApp
    where
        C: Into<String>,
        W: Into<String>,
    {
        Self::SendChatJoinRequestWebApp::new(
            self.clone(),
            payloads::SendChatJoinRequestWebApp::new(chat_join_request_query_id, web_app_url),
        )
    }

    type SetChatPhoto = MultipartRequest<payloads::SetChatPhoto>;

    fn set_chat_photo<C>(&self, chat_id: C, photo: InputFile) -> Self::SetChatPhoto
    where
        C: Into<Recipient>,
    {
        Self::SetChatPhoto::new(self.clone(), payloads::SetChatPhoto::new(chat_id, photo))
    }

    type DeleteChatPhoto = JsonRequest<payloads::DeleteChatPhoto>;

    fn delete_chat_photo<C>(&self, chat_id: C) -> Self::DeleteChatPhoto
    where
        C: Into<Recipient>,
    {
        Self::DeleteChatPhoto::new(self.clone(), payloads::DeleteChatPhoto::new(chat_id))
    }

    type SetChatTitle = JsonRequest<payloads::SetChatTitle>;

    fn set_chat_title<C, T>(&self, chat_id: C, title: T) -> Self::SetChatTitle
    where
        C: Into<Recipient>,
        T: Into<String>,
    {
        Self::SetChatTitle::new(self.clone(), payloads::SetChatTitle::new(chat_id, title))
    }

    type SetChatDescription = JsonRequest<payloads::SetChatDescription>;

    fn set_chat_description<C>(&self, chat_id: C) -> Self::SetChatDescription
    where
        C: Into<Recipient>,
    {
        Self::SetChatDescription::new(self.clone(), payloads::SetChatDescription::new(chat_id))
    }

    type PinChatMessage = JsonRequest<payloads::PinChatMessage>;

    fn pin_chat_message<C>(&self, chat_id: C, message_id: MessageId) -> Self::PinChatMessage
    where
        C: Into<Recipient>,
    {
        Self::PinChatMessage::new(self.clone(), payloads::PinChatMessage::new(chat_id, message_id))
    }

    type UnpinChatMessage = JsonRequest<payloads::UnpinChatMessage>;

    fn unpin_chat_message<C>(&self, chat_id: C) -> Self::UnpinChatMessage
    where
        C: Into<Recipient>,
    {
        Self::UnpinChatMessage::new(self.clone(), payloads::UnpinChatMessage::new(chat_id))
    }

    type LeaveChat = JsonRequest<payloads::LeaveChat>;

    fn leave_chat<C>(&self, chat_id: C) -> Self::LeaveChat
    where
        C: Into<Recipient>,
    {
        Self::LeaveChat::new(self.clone(), payloads::LeaveChat::new(chat_id))
    }

    type GetChat = JsonRequest<payloads::GetChat>;

    fn get_chat<C>(&self, chat_id: C) -> Self::GetChat
    where
        C: Into<Recipient>,
    {
        Self::GetChat::new(self.clone(), payloads::GetChat::new(chat_id))
    }

    type GetChatAdministrators = JsonRequest<payloads::GetChatAdministrators>;

    fn get_chat_administrators<C>(&self, chat_id: C) -> Self::GetChatAdministrators
    where
        C: Into<Recipient>,
    {
        Self::GetChatAdministrators::new(
            self.clone(),
            payloads::GetChatAdministrators::new(chat_id),
        )
    }

    type GetChatMembersCount = JsonRequest<payloads::GetChatMembersCount>;

    fn get_chat_members_count<C>(&self, chat_id: C) -> Self::GetChatMembersCount
    where
        C: Into<Recipient>,
    {
        Self::GetChatMembersCount::new(self.clone(), payloads::GetChatMembersCount::new(chat_id))
    }

    type GetChatMemberCount = JsonRequest<payloads::GetChatMemberCount>;

    fn get_chat_member_count<C>(&self, chat_id: C) -> Self::GetChatMemberCount
    where
        C: Into<Recipient>,
    {
        Self::GetChatMemberCount::new(self.clone(), payloads::GetChatMemberCount::new(chat_id))
    }

    type GetChatMember = JsonRequest<payloads::GetChatMember>;

    fn get_chat_member<C>(&self, chat_id: C, user_id: UserId) -> Self::GetChatMember
    where
        C: Into<Recipient>,
    {
        Self::GetChatMember::new(self.clone(), payloads::GetChatMember::new(chat_id, user_id))
    }

    type GetUserPersonalChatMessages = JsonRequest<payloads::GetUserPersonalChatMessages>;

    fn get_user_personal_chat_messages(
        &self,
        user_id: UserId,
        limit: u8,
    ) -> Self::GetUserPersonalChatMessages {
        Self::GetUserPersonalChatMessages::new(
            self.clone(),
            payloads::GetUserPersonalChatMessages::new(user_id, limit),
        )
    }

    type SetChatStickerSet = JsonRequest<payloads::SetChatStickerSet>;

    fn set_chat_sticker_set<C, S>(&self, chat_id: C, sticker_set_name: S) -> Self::SetChatStickerSet
    where
        C: Into<Recipient>,
        S: Into<String>,
    {
        Self::SetChatStickerSet::new(
            self.clone(),
            payloads::SetChatStickerSet::new(chat_id, sticker_set_name),
        )
    }

    type DeleteChatStickerSet = JsonRequest<payloads::DeleteChatStickerSet>;

    fn delete_chat_sticker_set<C>(&self, chat_id: C) -> Self::DeleteChatStickerSet
    where
        C: Into<Recipient>,
    {
        Self::DeleteChatStickerSet::new(self.clone(), payloads::DeleteChatStickerSet::new(chat_id))
    }

    type GetForumTopicIconStickers = JsonRequest<payloads::GetForumTopicIconStickers>;

    fn get_forum_topic_icon_stickers(&self) -> Self::GetForumTopicIconStickers {
        Self::GetForumTopicIconStickers::new(
            self.clone(),
            payloads::GetForumTopicIconStickers::new(),
        )
    }

    type CreateForumTopic = JsonRequest<payloads::CreateForumTopic>;

    fn create_forum_topic<C, N>(&self, chat_id: C, name: N) -> Self::CreateForumTopic
    where
        C: Into<Recipient>,
        N: Into<String>,
    {
        Self::CreateForumTopic::new(self.clone(), payloads::CreateForumTopic::new(chat_id, name))
    }

    type EditForumTopic = JsonRequest<payloads::EditForumTopic>;

    fn edit_forum_topic<C>(&self, chat_id: C, message_thread_id: ThreadId) -> Self::EditForumTopic
    where
        C: Into<Recipient>,
    {
        Self::EditForumTopic::new(
            self.clone(),
            payloads::EditForumTopic::new(chat_id, message_thread_id),
        )
    }

    type CloseForumTopic = JsonRequest<payloads::CloseForumTopic>;

    fn close_forum_topic<C>(&self, chat_id: C, message_thread_id: ThreadId) -> Self::CloseForumTopic
    where
        C: Into<Recipient>,
    {
        Self::CloseForumTopic::new(
            self.clone(),
            payloads::CloseForumTopic::new(chat_id, message_thread_id),
        )
    }

    type ReopenForumTopic = JsonRequest<payloads::ReopenForumTopic>;

    fn reopen_forum_topic<C>(
        &self,
        chat_id: C,
        message_thread_id: ThreadId,
    ) -> Self::ReopenForumTopic
    where
        C: Into<Recipient>,
    {
        Self::ReopenForumTopic::new(
            self.clone(),
            payloads::ReopenForumTopic::new(chat_id, message_thread_id),
        )
    }

    type DeleteForumTopic = JsonRequest<payloads::DeleteForumTopic>;

    fn delete_forum_topic<C>(
        &self,
        chat_id: C,
        message_thread_id: ThreadId,
    ) -> Self::DeleteForumTopic
    where
        C: Into<Recipient>,
    {
        Self::DeleteForumTopic::new(
            self.clone(),
            payloads::DeleteForumTopic::new(chat_id, message_thread_id),
        )
    }

    type UnpinAllForumTopicMessages = JsonRequest<payloads::UnpinAllForumTopicMessages>;

    fn unpin_all_forum_topic_messages<C>(
        &self,
        chat_id: C,
        message_thread_id: ThreadId,
    ) -> Self::UnpinAllForumTopicMessages
    where
        C: Into<Recipient>,
    {
        Self::UnpinAllForumTopicMessages::new(
            self.clone(),
            payloads::UnpinAllForumTopicMessages::new(chat_id, message_thread_id),
        )
    }

    type EditGeneralForumTopic = JsonRequest<payloads::EditGeneralForumTopic>;

    fn edit_general_forum_topic<C, N>(&self, chat_id: C, name: N) -> Self::EditGeneralForumTopic
    where
        C: Into<Recipient>,
        N: Into<String>,
    {
        Self::EditGeneralForumTopic::new(
            self.clone(),
            payloads::EditGeneralForumTopic::new(chat_id, name),
        )
    }

    type CloseGeneralForumTopic = JsonRequest<payloads::CloseGeneralForumTopic>;

    fn close_general_forum_topic<C>(&self, chat_id: C) -> Self::CloseGeneralForumTopic
    where
        C: Into<Recipient>,
    {
        Self::CloseGeneralForumTopic::new(
            self.clone(),
            payloads::CloseGeneralForumTopic::new(chat_id),
        )
    }

    type ReopenGeneralForumTopic = JsonRequest<payloads::ReopenGeneralForumTopic>;

    fn reopen_general_forum_topic<C>(&self, chat_id: C) -> Self::ReopenGeneralForumTopic
    where
        C: Into<Recipient>,
    {
        Self::ReopenGeneralForumTopic::new(
            self.clone(),
            payloads::ReopenGeneralForumTopic::new(chat_id),
        )
    }

    type HideGeneralForumTopic = JsonRequest<payloads::HideGeneralForumTopic>;

    fn hide_general_forum_topic<C>(&self, chat_id: C) -> Self::HideGeneralForumTopic
    where
        C: Into<Recipient>,
    {
        Self::HideGeneralForumTopic::new(
            self.clone(),
            payloads::HideGeneralForumTopic::new(chat_id),
        )
    }

    type UnhideGeneralForumTopic = JsonRequest<payloads::UnhideGeneralForumTopic>;

    fn unhide_general_forum_topic<C>(&self, chat_id: C) -> Self::UnhideGeneralForumTopic
    where
        C: Into<Recipient>,
    {
        Self::UnhideGeneralForumTopic::new(
            self.clone(),
            payloads::UnhideGeneralForumTopic::new(chat_id),
        )
    }

    type UnpinAllGeneralForumTopicMessages =
        JsonRequest<payloads::UnpinAllGeneralForumTopicMessages>;

    fn unpin_all_general_forum_topic_messages<C>(
        &self,
        chat_id: C,
    ) -> Self::UnpinAllGeneralForumTopicMessages
    where
        C: Into<Recipient>,
    {
        Self::UnpinAllGeneralForumTopicMessages::new(
            self.clone(),
            payloads::UnpinAllGeneralForumTopicMessages::new(chat_id),
        )
    }

    type AnswerCallbackQuery = JsonRequest<payloads::AnswerCallbackQuery>;

    fn answer_callback_query(
        &self,
        callback_query_id: CallbackQueryId,
    ) -> Self::AnswerCallbackQuery {
        Self::AnswerCallbackQuery::new(
            self.clone(),
            payloads::AnswerCallbackQuery::new(callback_query_id),
        )
    }

    type GetUserChatBoosts = JsonRequest<payloads::GetUserChatBoosts>;

    fn get_user_chat_boosts<C>(&self, chat_id: C, user_id: UserId) -> Self::GetUserChatBoosts
    where
        C: Into<Recipient>,
    {
        Self::GetUserChatBoosts::new(
            self.clone(),
            payloads::GetUserChatBoosts::new(chat_id, user_id),
        )
    }

    type SetMyCommands = JsonRequest<payloads::SetMyCommands>;

    fn set_my_commands<C>(&self, commands: C) -> Self::SetMyCommands
    where
        C: IntoIterator<Item = BotCommand>,
    {
        Self::SetMyCommands::new(self.clone(), payloads::SetMyCommands::new(commands))
    }

    type GetBusinessConnection = JsonRequest<payloads::GetBusinessConnection>;

    fn get_business_connection(
        &self,
        business_connection_id: BusinessConnectionId,
    ) -> Self::GetBusinessConnection {
        Self::GetBusinessConnection::new(
            self.clone(),
            payloads::GetBusinessConnection::new(business_connection_id),
        )
    }

    type GetMyCommands = JsonRequest<payloads::GetMyCommands>;

    fn get_my_commands(&self) -> Self::GetMyCommands {
        Self::GetMyCommands::new(self.clone(), payloads::GetMyCommands::new())
    }

    type SetMySettings = JsonRequest<payloads::SetMySettings>;

    fn set_my_settings(&self) -> Self::SetMySettings {
        Self::SetMySettings::new(self.clone(), payloads::SetMySettings::new())
    }

    type SetMyName = JsonRequest<payloads::SetMyName>;

    fn set_my_name(&self) -> Self::SetMyName {
        Self::SetMyName::new(self.clone(), payloads::SetMyName::new())
    }

    type GetMyName = JsonRequest<payloads::GetMyName>;

    fn get_my_name(&self) -> Self::GetMyName {
        Self::GetMyName::new(self.clone(), payloads::GetMyName::new())
    }

    type SetMyDescription = JsonRequest<payloads::SetMyDescription>;

    fn set_my_description(&self) -> Self::SetMyDescription {
        Self::SetMyDescription::new(self.clone(), payloads::SetMyDescription::new())
    }

    type GetMyDescription = JsonRequest<payloads::GetMyDescription>;

    fn get_my_description(&self) -> Self::GetMyDescription {
        Self::GetMyDescription::new(self.clone(), payloads::GetMyDescription::new())
    }

    type SetMyShortDescription = JsonRequest<payloads::SetMyShortDescription>;

    fn set_my_short_description(&self) -> Self::SetMyShortDescription {
        Self::SetMyShortDescription::new(self.clone(), payloads::SetMyShortDescription::new())
    }

    type GetMyShortDescription = JsonRequest<payloads::GetMyShortDescription>;
    fn get_my_short_description(&self) -> Self::GetMyShortDescription {
        Self::GetMyShortDescription::new(self.clone(), payloads::GetMyShortDescription::new())
    }

    type SetChatMenuButton = JsonRequest<payloads::SetChatMenuButton>;

    fn set_chat_menu_button(&self) -> Self::SetChatMenuButton {
        Self::SetChatMenuButton::new(self.clone(), payloads::SetChatMenuButton::new())
    }

    type GetChatMenuButton = JsonRequest<payloads::GetChatMenuButton>;

    fn get_chat_menu_button(&self) -> Self::GetChatMenuButton {
        Self::GetChatMenuButton::new(self.clone(), payloads::GetChatMenuButton::new())
    }

    type SetMyProfilePhoto = MultipartRequest<payloads::SetMyProfilePhoto>;

    fn set_my_profile_photo(&self, photo: InputProfilePhoto) -> Self::SetMyProfilePhoto {
        Self::SetMyProfilePhoto::new(self.clone(), payloads::SetMyProfilePhoto::new(photo))
    }

    type RemoveMyProfilePhoto = JsonRequest<payloads::RemoveMyProfilePhoto>;

    fn remove_my_profile_photo(&self) -> Self::RemoveMyProfilePhoto {
        Self::RemoveMyProfilePhoto::new(self.clone(), payloads::RemoveMyProfilePhoto::new())
    }

    type SetMyDefaultAdministratorRights = JsonRequest<payloads::SetMyDefaultAdministratorRights>;

    fn set_my_default_administrator_rights(&self) -> Self::SetMyDefaultAdministratorRights {
        Self::SetMyDefaultAdministratorRights::new(
            self.clone(),
            payloads::SetMyDefaultAdministratorRights::new(),
        )
    }

    type GetMyDefaultAdministratorRights = JsonRequest<payloads::GetMyDefaultAdministratorRights>;

    fn get_my_default_administrator_rights(&self) -> Self::GetMyDefaultAdministratorRights {
        Self::GetMyDefaultAdministratorRights::new(
            self.clone(),
            payloads::GetMyDefaultAdministratorRights::new(),
        )
    }

    type DeleteMyCommands = JsonRequest<payloads::DeleteMyCommands>;

    fn delete_my_commands(&self) -> Self::DeleteMyCommands {
        Self::DeleteMyCommands::new(self.clone(), payloads::DeleteMyCommands::new())
    }

    type AnswerInlineQuery = JsonRequest<payloads::AnswerInlineQuery>;

    fn answer_inline_query<R>(
        &self,
        inline_query_id: InlineQueryId,
        results: R,
    ) -> Self::AnswerInlineQuery
    where
        R: IntoIterator<Item = InlineQueryResult>,
    {
        Self::AnswerInlineQuery::new(
            self.clone(),
            payloads::AnswerInlineQuery::new(inline_query_id, results),
        )
    }

    type AnswerGuestQuery = JsonRequest<payloads::AnswerGuestQuery>;

    fn answer_guest_query<G>(
        &self,
        guest_query_id: G,
        result: InlineQueryResult,
    ) -> Self::AnswerGuestQuery
    where
        G: Into<String>,
    {
        Self::AnswerGuestQuery::new(
            self.clone(),
            payloads::AnswerGuestQuery::new(guest_query_id, result),
        )
    }

    type AnswerWebAppQuery = JsonRequest<payloads::AnswerWebAppQuery>;

    fn answer_web_app_query<W>(
        &self,
        web_app_query_id: W,
        result: InlineQueryResult,
    ) -> Self::AnswerWebAppQuery
    where
        W: Into<String>,
    {
        Self::AnswerWebAppQuery::new(
            self.clone(),
            payloads::AnswerWebAppQuery::new(web_app_query_id, result),
        )
    }

    type SavePreparedInlineMessage = JsonRequest<payloads::SavePreparedInlineMessage>;

    fn save_prepared_inline_message(
        &self,
        user_id: UserId,
        result: InlineQueryResult,
    ) -> Self::SavePreparedInlineMessage {
        Self::SavePreparedInlineMessage::new(
            self.clone(),
            payloads::SavePreparedInlineMessage::new(user_id, result),
        )
    }

    type GetManagedBotToken = JsonRequest<payloads::GetManagedBotToken>;

    fn get_managed_bot_token(&self, user_id: UserId) -> Self::GetManagedBotToken {
        Self::GetManagedBotToken::new(self.clone(), payloads::GetManagedBotToken::new(user_id))
    }

    type GetManagedBotAccessSettings = JsonRequest<payloads::GetManagedBotAccessSettings>;

    fn get_managed_bot_access_settings(
        &self,
        user_id: UserId,
    ) -> Self::GetManagedBotAccessSettings {
        Self::GetManagedBotAccessSettings::new(
            self.clone(),
            payloads::GetManagedBotAccessSettings::new(user_id),
        )
    }

    type SetManagedBotAccessSettings = JsonRequest<payloads::SetManagedBotAccessSettings>;

    fn set_managed_bot_access_settings(
        &self,
        user_id: UserId,
        is_access_restricted: bool,
    ) -> Self::SetManagedBotAccessSettings {
        Self::SetManagedBotAccessSettings::new(
            self.clone(),
            payloads::SetManagedBotAccessSettings::new(user_id, is_access_restricted),
        )
    }

    type ReplaceManagedBotToken = JsonRequest<payloads::ReplaceManagedBotToken>;

    fn replace_managed_bot_token(&self, user_id: UserId) -> Self::ReplaceManagedBotToken {
        Self::ReplaceManagedBotToken::new(
            self.clone(),
            payloads::ReplaceManagedBotToken::new(user_id),
        )
    }

    type SavePreparedKeyboardButton = JsonRequest<payloads::SavePreparedKeyboardButton>;

    fn save_prepared_keyboard_button(
        &self,
        user_id: UserId,
        button: KeyboardButton,
    ) -> Self::SavePreparedKeyboardButton {
        Self::SavePreparedKeyboardButton::new(
            self.clone(),
            payloads::SavePreparedKeyboardButton::new(user_id, button),
        )
    }

    type EditMessageText = MultipartRequest<payloads::EditMessageText>;

    fn edit_message_text<C>(&self, chat_id: C, message_id: MessageId) -> Self::EditMessageText
    where
        C: Into<Recipient>,
    {
        Self::EditMessageText::new(
            self.clone(),
            payloads::EditMessageText::new(chat_id, message_id),
        )
    }

    type EditMessageTextInline = MultipartRequest<payloads::EditMessageTextInline>;

    fn edit_message_text_inline<I>(&self, inline_message_id: I) -> Self::EditMessageTextInline
    where
        I: Into<String>,
    {
        Self::EditMessageTextInline::new(
            self.clone(),
            payloads::EditMessageTextInline::new(inline_message_id),
        )
    }

    type EditMessageCaption = JsonRequest<payloads::EditMessageCaption>;

    fn edit_message_caption<C>(&self, chat_id: C, message_id: MessageId) -> Self::EditMessageCaption
    where
        C: Into<Recipient>,
    {
        Self::EditMessageCaption::new(
            self.clone(),
            payloads::EditMessageCaption::new(chat_id, message_id),
        )
    }

    type EditMessageCaptionInline = JsonRequest<payloads::EditMessageCaptionInline>;

    fn edit_message_caption_inline<I>(&self, inline_message_id: I) -> Self::EditMessageCaptionInline
    where
        I: Into<String>,
    {
        Self::EditMessageCaptionInline::new(
            self.clone(),
            payloads::EditMessageCaptionInline::new(inline_message_id),
        )
    }

    type EditMessageMedia = MultipartRequest<payloads::EditMessageMedia>;

    fn edit_message_media<C>(
        &self,
        chat_id: C,
        message_id: MessageId,
        media: InputMedia,
    ) -> Self::EditMessageMedia
    where
        C: Into<Recipient>,
    {
        Self::EditMessageMedia::new(
            self.clone(),
            payloads::EditMessageMedia::new(chat_id, message_id, media),
        )
    }

    type EditMessageMediaInline = MultipartRequest<payloads::EditMessageMediaInline>;

    fn edit_message_media_inline<I>(
        &self,
        inline_message_id: I,
        media: InputMedia,
    ) -> Self::EditMessageMediaInline
    where
        I: Into<String>,
    {
        Self::EditMessageMediaInline::new(
            self.clone(),
            payloads::EditMessageMediaInline::new(inline_message_id, media),
        )
    }

    type EditMessageReplyMarkup = JsonRequest<payloads::EditMessageReplyMarkup>;

    fn edit_message_reply_markup<C>(
        &self,
        chat_id: C,
        message_id: MessageId,
    ) -> Self::EditMessageReplyMarkup
    where
        C: Into<Recipient>,
    {
        Self::EditMessageReplyMarkup::new(
            self.clone(),
            payloads::EditMessageReplyMarkup::new(chat_id, message_id),
        )
    }

    type EditMessageReplyMarkupInline = JsonRequest<payloads::EditMessageReplyMarkupInline>;

    fn edit_message_reply_markup_inline<I>(
        &self,
        inline_message_id: I,
    ) -> Self::EditMessageReplyMarkupInline
    where
        I: Into<String>,
    {
        Self::EditMessageReplyMarkupInline::new(
            self.clone(),
            payloads::EditMessageReplyMarkupInline::new(inline_message_id),
        )
    }

    type EditEphemeralMessageText = MultipartRequest<payloads::EditEphemeralMessageText>;

    fn edit_ephemeral_message_text<C>(
        &self,
        chat_id: C,
        receiver_user_id: i64,
        ephemeral_message_id: MessageId,
    ) -> Self::EditEphemeralMessageText
    where
        C: Into<Recipient>,
    {
        Self::EditEphemeralMessageText::new(
            self.clone(),
            payloads::EditEphemeralMessageText::new(
                chat_id,
                receiver_user_id,
                ephemeral_message_id,
            ),
        )
    }

    type EditEphemeralMessageCaption = JsonRequest<payloads::EditEphemeralMessageCaption>;

    fn edit_ephemeral_message_caption<C>(
        &self,
        chat_id: C,
        receiver_user_id: i64,
        ephemeral_message_id: MessageId,
    ) -> Self::EditEphemeralMessageCaption
    where
        C: Into<Recipient>,
    {
        Self::EditEphemeralMessageCaption::new(
            self.clone(),
            payloads::EditEphemeralMessageCaption::new(
                chat_id,
                receiver_user_id,
                ephemeral_message_id,
            ),
        )
    }

    type EditEphemeralMessageMedia = MultipartRequest<payloads::EditEphemeralMessageMedia>;

    fn edit_ephemeral_message_media<C>(
        &self,
        chat_id: C,
        receiver_user_id: i64,
        ephemeral_message_id: MessageId,
        media: InputMedia,
    ) -> Self::EditEphemeralMessageMedia
    where
        C: Into<Recipient>,
    {
        Self::EditEphemeralMessageMedia::new(
            self.clone(),
            payloads::EditEphemeralMessageMedia::new(
                chat_id,
                receiver_user_id,
                ephemeral_message_id,
                media,
            ),
        )
    }

    type EditEphemeralMessageReplyMarkup = JsonRequest<payloads::EditEphemeralMessageReplyMarkup>;

    fn edit_ephemeral_message_reply_markup<C>(
        &self,
        chat_id: C,
        receiver_user_id: i64,
        ephemeral_message_id: MessageId,
    ) -> Self::EditEphemeralMessageReplyMarkup
    where
        C: Into<Recipient>,
    {
        Self::EditEphemeralMessageReplyMarkup::new(
            self.clone(),
            payloads::EditEphemeralMessageReplyMarkup::new(
                chat_id,
                receiver_user_id,
                ephemeral_message_id,
            ),
        )
    }

    type StopPoll = JsonRequest<payloads::StopPoll>;

    fn stop_poll<C>(&self, chat_id: C, message_id: MessageId) -> Self::StopPoll
    where
        C: Into<Recipient>,
    {
        Self::StopPoll::new(self.clone(), payloads::StopPoll::new(chat_id, message_id))
    }

    type ApproveSuggestedPost = JsonRequest<payloads::ApproveSuggestedPost>;

    fn approve_suggested_post<C>(
        &self,
        chat_id: C,
        message_id: MessageId,
    ) -> Self::ApproveSuggestedPost
    where
        C: Into<ChatId>,
    {
        Self::ApproveSuggestedPost::new(
            self.clone(),
            payloads::ApproveSuggestedPost::new(chat_id, message_id),
        )
    }

    type DeclineSuggestedPost = JsonRequest<payloads::DeclineSuggestedPost>;

    fn decline_suggested_post<C>(
        &self,
        chat_id: C,
        message_id: MessageId,
    ) -> Self::DeclineSuggestedPost
    where
        C: Into<ChatId>,
    {
        Self::DeclineSuggestedPost::new(
            self.clone(),
            payloads::DeclineSuggestedPost::new(chat_id, message_id),
        )
    }

    type DeleteMessage = JsonRequest<payloads::DeleteMessage>;

    fn delete_message<C>(&self, chat_id: C, message_id: MessageId) -> Self::DeleteMessage
    where
        C: Into<Recipient>,
    {
        Self::DeleteMessage::new(self.clone(), payloads::DeleteMessage::new(chat_id, message_id))
    }

    type DeleteEphemeralMessage = JsonRequest<payloads::DeleteEphemeralMessage>;

    fn delete_ephemeral_message<C>(
        &self,
        chat_id: C,
        receiver_user_id: i64,
        ephemeral_message_id: MessageId,
    ) -> Self::DeleteEphemeralMessage
    where
        C: Into<Recipient>,
    {
        Self::DeleteEphemeralMessage::new(
            self.clone(),
            payloads::DeleteEphemeralMessage::new(chat_id, receiver_user_id, ephemeral_message_id),
        )
    }

    type DeleteMessages = JsonRequest<payloads::DeleteMessages>;
    fn delete_messages<C, M>(&self, chat_id: C, message_ids: M) -> Self::DeleteMessages
    where
        C: Into<Recipient>,
        M: IntoIterator<Item = MessageId>,
    {
        Self::DeleteMessages::new(self.clone(), payloads::DeleteMessages::new(chat_id, message_ids))
    }

    type DeleteMessageReaction = JsonRequest<payloads::DeleteMessageReaction>;

    fn delete_message_reaction<C>(
        &self,
        chat_id: C,
        message_id: MessageId,
    ) -> Self::DeleteMessageReaction
    where
        C: Into<Recipient>,
    {
        Self::DeleteMessageReaction::new(
            self.clone(),
            payloads::DeleteMessageReaction::new(chat_id, message_id),
        )
    }

    type DeleteAllMessageReactions = JsonRequest<payloads::DeleteAllMessageReactions>;

    fn delete_all_message_reactions<C>(&self, chat_id: C) -> Self::DeleteAllMessageReactions
    where
        C: Into<Recipient>,
    {
        Self::DeleteAllMessageReactions::new(
            self.clone(),
            payloads::DeleteAllMessageReactions::new(chat_id),
        )
    }

    type SendSticker = MultipartRequest<payloads::SendSticker>;

    fn send_sticker(&self, sticker: InputFile) -> Self::SendSticker {
        Self::SendSticker::new(self.clone(), payloads::SendSticker::new(sticker))
    }

    type GetStickerSet = JsonRequest<payloads::GetStickerSet>;

    fn get_sticker_set<N>(&self, name: N) -> Self::GetStickerSet
    where
        N: Into<String>,
    {
        Self::GetStickerSet::new(self.clone(), payloads::GetStickerSet::new(name))
    }

    type GetCustomEmojiStickers = JsonRequest<payloads::GetCustomEmojiStickers>;

    fn get_custom_emoji_stickers<C>(&self, custom_emoji_ids: C) -> Self::GetCustomEmojiStickers
    where
        C: IntoIterator<Item = CustomEmojiId>,
    {
        Self::GetCustomEmojiStickers::new(
            self.clone(),
            payloads::GetCustomEmojiStickers::new(custom_emoji_ids),
        )
    }

    type UploadStickerFile = MultipartRequest<payloads::UploadStickerFile>;

    fn upload_sticker_file(
        &self,
        user_id: UserId,
        sticker: InputFile,
        sticker_format: StickerFormat,
    ) -> Self::UploadStickerFile {
        Self::UploadStickerFile::new(
            self.clone(),
            payloads::UploadStickerFile::new(user_id, sticker, sticker_format),
        )
    }

    type CreateNewStickerSet = MultipartRequest<payloads::CreateNewStickerSet>;

    fn create_new_sticker_set<N, T, S>(
        &self,
        user_id: UserId,
        name: N,
        title: T,
        stickers: S,
    ) -> Self::CreateNewStickerSet
    where
        N: Into<String>,
        T: Into<String>,
        S: IntoIterator<Item = InputSticker>,
    {
        Self::CreateNewStickerSet::new(
            self.clone(),
            payloads::CreateNewStickerSet::new(user_id, name, title, stickers),
        )
    }

    type AddStickerToSet = MultipartRequest<payloads::AddStickerToSet>;

    fn add_sticker_to_set<N>(
        &self,
        user_id: UserId,
        name: N,
        sticker: InputSticker,
    ) -> Self::AddStickerToSet
    where
        N: Into<String>,
    {
        Self::AddStickerToSet::new(
            self.clone(),
            payloads::AddStickerToSet::new(user_id, name, sticker),
        )
    }

    type SetStickerPositionInSet = JsonRequest<payloads::SetStickerPositionInSet>;

    fn set_sticker_position_in_set<S>(
        &self,
        sticker: S,
        position: u32,
    ) -> Self::SetStickerPositionInSet
    where
        S: Into<String>,
    {
        Self::SetStickerPositionInSet::new(
            self.clone(),
            payloads::SetStickerPositionInSet::new(sticker, position),
        )
    }

    type DeleteStickerFromSet = JsonRequest<payloads::DeleteStickerFromSet>;

    fn delete_sticker_from_set<S>(&self, sticker: S) -> Self::DeleteStickerFromSet
    where
        S: Into<String>,
    {
        Self::DeleteStickerFromSet::new(self.clone(), payloads::DeleteStickerFromSet::new(sticker))
    }

    type ReplaceStickerInSet = MultipartRequest<payloads::ReplaceStickerInSet>;

    fn replace_sticker_in_set<N, O>(
        &self,
        user_id: UserId,
        name: N,
        old_sticker: O,
        sticker: InputSticker,
    ) -> Self::ReplaceStickerInSet
    where
        N: Into<String>,
        O: Into<String>,
    {
        Self::ReplaceStickerInSet::new(
            self.clone(),
            payloads::ReplaceStickerInSet {
                user_id,
                name: name.into(),
                old_sticker: old_sticker.into(),
                sticker,
            },
        )
    }

    type SetStickerSetThumbnail = MultipartRequest<payloads::SetStickerSetThumbnail>;

    fn set_sticker_set_thumbnail<N>(
        &self,
        name: N,
        user_id: UserId,
        format: StickerFormat,
    ) -> Self::SetStickerSetThumbnail
    where
        N: Into<String>,
    {
        Self::SetStickerSetThumbnail::new(
            self.clone(),
            payloads::SetStickerSetThumbnail::new(name, user_id, format),
        )
    }

    type SetCustomEmojiStickerSetThumbnail =
        JsonRequest<payloads::SetCustomEmojiStickerSetThumbnail>;

    fn set_custom_emoji_sticker_set_thumbnail<N>(
        &self,
        name: N,
    ) -> Self::SetCustomEmojiStickerSetThumbnail
    where
        N: Into<String>,
    {
        Self::SetCustomEmojiStickerSetThumbnail::new(
            self.clone(),
            payloads::SetCustomEmojiStickerSetThumbnail::new(name),
        )
    }

    type SetStickerSetTitle = JsonRequest<payloads::SetStickerSetTitle>;

    fn set_sticker_set_title<N, T>(&self, name: N, title: T) -> Self::SetStickerSetTitle
    where
        N: Into<String>,
        T: Into<String>,
    {
        Self::SetStickerSetTitle::new(self.clone(), payloads::SetStickerSetTitle::new(name, title))
    }

    type DeleteStickerSet = JsonRequest<payloads::DeleteStickerSet>;

    fn delete_sticker_set<N>(&self, name: N) -> Self::DeleteStickerSet
    where
        N: Into<String>,
    {
        Self::DeleteStickerSet::new(self.clone(), payloads::DeleteStickerSet::new(name))
    }

    type SetStickerEmojiList = JsonRequest<payloads::SetStickerEmojiList>;

    fn set_sticker_emoji_list<S, E>(&self, sticker: S, emoji_list: E) -> Self::SetStickerEmojiList
    where
        S: Into<String>,
        E: IntoIterator<Item = String>,
    {
        Self::SetStickerEmojiList::new(
            self.clone(),
            payloads::SetStickerEmojiList::new(sticker, emoji_list),
        )
    }

    type SetStickerKeywords = JsonRequest<payloads::SetStickerKeywords>;

    fn set_sticker_keywords<S>(&self, sticker: S) -> Self::SetStickerKeywords
    where
        S: Into<String>,
    {
        Self::SetStickerKeywords::new(self.clone(), payloads::SetStickerKeywords::new(sticker))
    }

    type SetStickerMaskPosition = JsonRequest<payloads::SetStickerMaskPosition>;

    fn set_sticker_mask_position<S>(&self, sticker: S) -> Self::SetStickerMaskPosition
    where
        S: Into<String>,
    {
        Self::SetStickerMaskPosition::new(
            self.clone(),
            payloads::SetStickerMaskPosition::new(sticker),
        )
    }

    type GetAvailableGifts = JsonRequest<payloads::GetAvailableGifts>;

    fn get_available_gifts(&self) -> Self::GetAvailableGifts {
        Self::GetAvailableGifts::new(self.clone(), payloads::GetAvailableGifts::new())
    }

    type SendGift = JsonRequest<payloads::SendGift>;

    fn send_gift(&self, user_id: UserId, gift_id: GiftId) -> Self::SendGift {
        Self::SendGift::new(self.clone(), payloads::SendGift::new(user_id, gift_id))
    }

    type SendGiftChat = JsonRequest<payloads::SendGiftChat>;

    fn send_gift_chat<C>(&self, chat_id: C, gift_id: GiftId) -> Self::SendGiftChat
    where
        C: Into<Recipient>,
    {
        Self::SendGiftChat::new(self.clone(), payloads::SendGiftChat::new(chat_id, gift_id))
    }

    type GiftPremiumSubscription = JsonRequest<payloads::GiftPremiumSubscription>;

    fn gift_premium_subscription(
        &self,
        user_id: UserId,
        month_count: u8,
        star_count: u64,
    ) -> Self::GiftPremiumSubscription {
        Self::GiftPremiumSubscription::new(
            self.clone(),
            payloads::GiftPremiumSubscription::new(user_id, month_count, star_count),
        )
    }

    type VerifyUser = JsonRequest<payloads::VerifyUser>;

    fn verify_user(&self, user_id: UserId) -> Self::VerifyUser {
        Self::VerifyUser::new(self.clone(), payloads::VerifyUser::new(user_id))
    }

    type VerifyChat = JsonRequest<payloads::VerifyChat>;

    fn verify_chat<C>(&self, chat_id: C) -> Self::VerifyChat
    where
        C: Into<Recipient>,
    {
        Self::VerifyChat::new(self.clone(), payloads::VerifyChat::new(chat_id))
    }

    type RemoveUserVerification = JsonRequest<payloads::RemoveUserVerification>;

    fn remove_user_verification(&self, user_id: UserId) -> Self::RemoveUserVerification {
        Self::RemoveUserVerification::new(
            self.clone(),
            payloads::RemoveUserVerification::new(user_id),
        )
    }

    type RemoveChatVerification = JsonRequest<payloads::RemoveChatVerification>;

    fn remove_chat_verification<C>(&self, chat_id: C) -> Self::RemoveChatVerification
    where
        C: Into<Recipient>,
    {
        Self::RemoveChatVerification::new(
            self.clone(),
            payloads::RemoveChatVerification::new(chat_id),
        )
    }

    type ReadBusinessMessage = JsonRequest<payloads::ReadBusinessMessage>;

    fn read_business_message<C>(
        &self,
        business_connection_id: BusinessConnectionId,
        chat_id: C,
        message_id: MessageId,
    ) -> Self::ReadBusinessMessage
    where
        C: Into<ChatId>,
    {
        Self::ReadBusinessMessage::new(
            self.clone(),
            payloads::ReadBusinessMessage::new(business_connection_id, chat_id, message_id),
        )
    }

    type DeleteBusinessMessages = JsonRequest<payloads::DeleteBusinessMessages>;

    fn delete_business_messages<M>(
        &self,
        business_connection_id: BusinessConnectionId,
        message_ids: M,
    ) -> Self::DeleteBusinessMessages
    where
        M: IntoIterator<Item = MessageId>,
    {
        Self::DeleteBusinessMessages::new(
            self.clone(),
            payloads::DeleteBusinessMessages::new(business_connection_id, message_ids),
        )
    }

    type SetBusinessAccountName = JsonRequest<payloads::SetBusinessAccountName>;

    fn set_business_account_name<F>(
        &self,
        business_connection_id: BusinessConnectionId,
        first_name: F,
    ) -> Self::SetBusinessAccountName
    where
        F: Into<String>,
    {
        Self::SetBusinessAccountName::new(
            self.clone(),
            payloads::SetBusinessAccountName::new(business_connection_id, first_name),
        )
    }

    type SetBusinessAccountUsername = JsonRequest<payloads::SetBusinessAccountUsername>;

    fn set_business_account_username(
        &self,
        business_connection_id: BusinessConnectionId,
    ) -> Self::SetBusinessAccountUsername {
        Self::SetBusinessAccountUsername::new(
            self.clone(),
            payloads::SetBusinessAccountUsername::new(business_connection_id),
        )
    }

    type SetBusinessAccountBio = JsonRequest<payloads::SetBusinessAccountBio>;

    fn set_business_account_bio(
        &self,
        business_connection_id: BusinessConnectionId,
    ) -> Self::SetBusinessAccountBio {
        Self::SetBusinessAccountBio::new(
            self.clone(),
            payloads::SetBusinessAccountBio::new(business_connection_id),
        )
    }

    type SetBusinessAccountProfilePhoto =
        MultipartRequest<payloads::SetBusinessAccountProfilePhoto>;

    fn set_business_account_profile_photo(
        &self,
        business_connection_id: BusinessConnectionId,
        photo: InputProfilePhoto,
    ) -> Self::SetBusinessAccountProfilePhoto {
        Self::SetBusinessAccountProfilePhoto::new(
            self.clone(),
            payloads::SetBusinessAccountProfilePhoto::new(business_connection_id, photo),
        )
    }

    type RemoveBusinessAccountProfilePhoto =
        JsonRequest<payloads::RemoveBusinessAccountProfilePhoto>;

    fn remove_business_account_profile_photo(
        &self,
        business_connection_id: BusinessConnectionId,
    ) -> Self::RemoveBusinessAccountProfilePhoto {
        Self::RemoveBusinessAccountProfilePhoto::new(
            self.clone(),
            payloads::RemoveBusinessAccountProfilePhoto::new(business_connection_id),
        )
    }

    type SetBusinessAccountGiftSettings = JsonRequest<payloads::SetBusinessAccountGiftSettings>;

    fn set_business_account_gift_settings(
        &self,
        business_connection_id: BusinessConnectionId,
        show_gift_button: bool,
        accepted_gift_types: AcceptedGiftTypes,
    ) -> Self::SetBusinessAccountGiftSettings {
        Self::SetBusinessAccountGiftSettings::new(
            self.clone(),
            payloads::SetBusinessAccountGiftSettings::new(
                business_connection_id,
                show_gift_button,
                accepted_gift_types,
            ),
        )
    }

    type GetBusinessAccountStarBalance = JsonRequest<payloads::GetBusinessAccountStarBalance>;

    fn get_business_account_star_balance(
        &self,
        business_connection_id: BusinessConnectionId,
    ) -> Self::GetBusinessAccountStarBalance {
        Self::GetBusinessAccountStarBalance::new(
            self.clone(),
            payloads::GetBusinessAccountStarBalance::new(business_connection_id),
        )
    }

    type TransferBusinessAccountStars = JsonRequest<payloads::TransferBusinessAccountStars>;

    fn transfer_business_account_stars(
        &self,
        business_connection_id: BusinessConnectionId,
        star_count: u64,
    ) -> Self::TransferBusinessAccountStars {
        Self::TransferBusinessAccountStars::new(
            self.clone(),
            payloads::TransferBusinessAccountStars::new(business_connection_id, star_count),
        )
    }

    type GetBusinessAccountGifts = JsonRequest<payloads::GetBusinessAccountGifts>;

    fn get_business_account_gifts(
        &self,
        business_connection_id: BusinessConnectionId,
    ) -> Self::GetBusinessAccountGifts {
        Self::GetBusinessAccountGifts::new(
            self.clone(),
            payloads::GetBusinessAccountGifts::new(business_connection_id),
        )
    }

    type GetUserGifts = JsonRequest<payloads::GetUserGifts>;

    fn get_user_gifts(&self, user_id: UserId) -> Self::GetUserGifts {
        Self::GetUserGifts::new(self.clone(), payloads::GetUserGifts::new(user_id))
    }

    type GetUserProfileAudios = JsonRequest<payloads::GetUserProfileAudios>;

    fn get_user_profile_audios(&self, user_id: UserId) -> Self::GetUserProfileAudios {
        Self::GetUserProfileAudios::new(self.clone(), payloads::GetUserProfileAudios::new(user_id))
    }

    type GetChatGifts = JsonRequest<payloads::GetChatGifts>;

    fn get_chat_gifts<C>(&self, chat_id: C) -> Self::GetChatGifts
    where
        C: Into<Recipient>,
    {
        Self::GetChatGifts::new(self.clone(), payloads::GetChatGifts::new(chat_id))
    }

    type ConvertGiftToStars = JsonRequest<payloads::ConvertGiftToStars>;

    fn convert_gift_to_stars(
        &self,
        business_connection_id: BusinessConnectionId,
        owned_gift_id: OwnedGiftId,
    ) -> Self::ConvertGiftToStars {
        Self::ConvertGiftToStars::new(
            self.clone(),
            payloads::ConvertGiftToStars::new(business_connection_id, owned_gift_id),
        )
    }

    type UpgradeGift = JsonRequest<payloads::UpgradeGift>;

    fn upgrade_gift(
        &self,
        business_connection_id: BusinessConnectionId,
        owned_gift_id: OwnedGiftId,
    ) -> Self::UpgradeGift {
        Self::UpgradeGift::new(
            self.clone(),
            payloads::UpgradeGift::new(business_connection_id, owned_gift_id),
        )
    }

    type TransferGift = JsonRequest<payloads::TransferGift>;

    fn transfer_gift<C>(
        &self,
        business_connection_id: BusinessConnectionId,
        owned_gift_id: OwnedGiftId,
        new_owner_chat_id: C,
    ) -> Self::TransferGift
    where
        C: Into<ChatId>,
    {
        Self::TransferGift::new(
            self.clone(),
            payloads::TransferGift::new(business_connection_id, owned_gift_id, new_owner_chat_id),
        )
    }

    type RepostStory = JsonRequest<payloads::RepostStory>;

    fn repost_story<F>(
        &self,
        business_connection_id: BusinessConnectionId,
        from_chat_id: F,
        from_story_id: StoryId,
        active_period: Seconds,
    ) -> Self::RepostStory
    where
        F: Into<Recipient>,
    {
        Self::RepostStory::new(
            self.clone(),
            payloads::RepostStory::new(
                business_connection_id,
                from_chat_id,
                from_story_id,
                active_period,
            ),
        )
    }

    type PostStory = MultipartRequest<payloads::PostStory>;

    fn post_story(
        &self,
        business_connection_id: BusinessConnectionId,
        content: InputStoryContent,
        active_period: Seconds,
    ) -> Self::PostStory {
        Self::PostStory::new(
            self.clone(),
            payloads::PostStory::new(business_connection_id, content, active_period),
        )
    }

    type EditStory = MultipartRequest<payloads::EditStory>;

    fn edit_story(
        &self,
        business_connection_id: BusinessConnectionId,
        story_id: StoryId,
        content: InputStoryContent,
    ) -> Self::EditStory {
        Self::EditStory::new(
            self.clone(),
            payloads::EditStory::new(business_connection_id, story_id, content),
        )
    }

    type DeleteStory = JsonRequest<payloads::DeleteStory>;

    fn delete_story(
        &self,
        business_connection_id: BusinessConnectionId,
        story_id: StoryId,
    ) -> Self::DeleteStory {
        Self::DeleteStory::new(
            self.clone(),
            payloads::DeleteStory::new(business_connection_id, story_id),
        )
    }

    type SendInvoice = JsonRequest<payloads::SendInvoice>;

    fn send_invoice<Ch, T, D, Pa, C, Pri>(
        &self,
        chat_id: Ch,
        title: T,
        description: D,
        payload: Pa,
        currency: C,
        prices: Pri,
    ) -> Self::SendInvoice
    where
        Ch: Into<Recipient>,
        T: Into<String>,
        D: Into<String>,
        Pa: Into<String>,
        C: Into<String>,
        Pri: IntoIterator<Item = LabeledPrice>,
    {
        Self::SendInvoice::new(
            self.clone(),
            payloads::SendInvoice::new(chat_id, title, description, payload, currency, prices),
        )
    }

    type CreateInvoiceLink = JsonRequest<payloads::CreateInvoiceLink>;

    fn create_invoice_link<T, D, Pa, C, Pri>(
        &self,
        title: T,
        description: D,
        payload: Pa,
        currency: C,
        prices: Pri,
    ) -> Self::CreateInvoiceLink
    where
        T: Into<String>,
        D: Into<String>,
        Pa: Into<String>,
        C: Into<String>,
        Pri: IntoIterator<Item = LabeledPrice>,
    {
        Self::CreateInvoiceLink::new(
            self.clone(),
            payloads::CreateInvoiceLink::new(title, description, payload, currency, prices),
        )
    }

    type AnswerShippingQuery = JsonRequest<payloads::AnswerShippingQuery>;

    fn answer_shipping_query(
        &self,
        shipping_query_id: ShippingQueryId,
        ok: bool,
    ) -> Self::AnswerShippingQuery {
        Self::AnswerShippingQuery::new(
            self.clone(),
            payloads::AnswerShippingQuery::new(shipping_query_id, ok),
        )
    }

    type AnswerPreCheckoutQuery = JsonRequest<payloads::AnswerPreCheckoutQuery>;

    fn answer_pre_checkout_query(
        &self,
        pre_checkout_query_id: PreCheckoutQueryId,
        ok: bool,
    ) -> Self::AnswerPreCheckoutQuery {
        Self::AnswerPreCheckoutQuery::new(
            self.clone(),
            payloads::AnswerPreCheckoutQuery::new(pre_checkout_query_id, ok),
        )
    }

    type GetMyStarBalance = JsonRequest<payloads::GetMyStarBalance>;

    fn get_my_star_balance(&self) -> Self::GetMyStarBalance {
        Self::GetMyStarBalance::new(self.clone(), payloads::GetMyStarBalance::new())
    }

    type GetStarTransactions = JsonRequest<payloads::GetStarTransactions>;

    fn get_star_transactions(&self) -> Self::GetStarTransactions {
        Self::GetStarTransactions::new(self.clone(), payloads::GetStarTransactions::new())
    }

    type RefundStarPayment = JsonRequest<payloads::RefundStarPayment>;

    fn refund_star_payment(
        &self,
        user_id: UserId,
        telegram_payment_charge_id: TelegramTransactionId,
    ) -> Self::RefundStarPayment {
        Self::RefundStarPayment::new(
            self.clone(),
            payloads::RefundStarPayment::new(user_id, telegram_payment_charge_id),
        )
    }

    type EditUserStarSubscription = JsonRequest<payloads::EditUserStarSubscription>;

    fn edit_user_star_subscription(
        &self,
        user_id: UserId,
        telegram_payment_charge_id: TelegramTransactionId,
        is_canceled: bool,
    ) -> Self::EditUserStarSubscription {
        Self::EditUserStarSubscription::new(
            self.clone(),
            payloads::EditUserStarSubscription::new(
                user_id,
                telegram_payment_charge_id,
                is_canceled,
            ),
        )
    }

    type SetPassportDataErrors = JsonRequest<payloads::SetPassportDataErrors>;

    fn set_passport_data_errors<E>(&self, user_id: UserId, errors: E) -> Self::SetPassportDataErrors
    where
        E: IntoIterator<Item = crate::types::PassportElementError>,
    {
        Self::SetPassportDataErrors::new(
            self.clone(),
            payloads::SetPassportDataErrors::new(user_id, errors),
        )
    }

    type SendGame = JsonRequest<payloads::SendGame>;

    fn send_game<C, G>(&self, chat_id: C, game_short_name: G) -> Self::SendGame
    where
        C: Into<ChatId>,
        G: Into<String>,
    {
        Self::SendGame::new(self.clone(), payloads::SendGame::new(chat_id, game_short_name))
    }

    type SetGameScore = JsonRequest<payloads::SetGameScore>;

    fn set_game_score<C>(
        &self,
        user_id: UserId,
        score: u64,
        chat_id: C,
        message_id: MessageId,
    ) -> Self::SetGameScore
    where
        C: Into<ChatId>,
    {
        Self::SetGameScore::new(
            self.clone(),
            payloads::SetGameScore::new(user_id, score, chat_id, message_id),
        )
    }

    type SetGameScoreInline = JsonRequest<payloads::SetGameScoreInline>;

    fn set_game_score_inline<I>(
        &self,
        user_id: UserId,
        score: u64,
        inline_message_id: I,
    ) -> Self::SetGameScoreInline
    where
        I: Into<String>,
    {
        Self::SetGameScoreInline::new(
            self.clone(),
            payloads::SetGameScoreInline::new(user_id, score, inline_message_id),
        )
    }

    type GetGameHighScores = JsonRequest<payloads::GetGameHighScores>;

    fn get_game_high_scores<T>(&self, user_id: UserId, target: T) -> Self::GetGameHighScores
    where
        T: Into<crate::types::TargetMessage>,
    {
        Self::GetGameHighScores::new(
            self.clone(),
            payloads::GetGameHighScores::new(user_id, target),
        )
    }

    type LogOut = JsonRequest<payloads::LogOut>;

    fn log_out(&self) -> Self::LogOut {
        Self::LogOut::new(self.clone(), payloads::LogOut::new())
    }

    type Close = JsonRequest<payloads::Close>;

    fn close(&self) -> Self::Close {
        Self::Close::new(self.clone(), payloads::Close::new())
    }

    type CopyMessage = JsonRequest<payloads::CopyMessage>;

    fn copy_message<C, F>(
        &self,
        chat_id: C,
        from_chat_id: F,
        message_id: MessageId,
    ) -> Self::CopyMessage
    where
        C: Into<Recipient>,
        F: Into<Recipient>,
    {
        Self::CopyMessage::new(
            self.clone(),
            payloads::CopyMessage::new(chat_id, from_chat_id, message_id),
        )
    }

    type CopyMessages = JsonRequest<payloads::CopyMessages>;
    fn copy_messages<C, F, M>(
        &self,
        chat_id: C,
        from_chat_id: F,
        message_ids: M,
    ) -> Self::CopyMessages
    where
        C: Into<Recipient>,
        F: Into<Recipient>,
        M: IntoIterator<Item = MessageId>,
    {
        Self::CopyMessages::new(
            self.clone(),
            payloads::CopyMessages::new(chat_id, from_chat_id, message_ids),
        )
    }

    type UnpinAllChatMessages = JsonRequest<payloads::UnpinAllChatMessages>;

    fn unpin_all_chat_messages<C>(&self, chat_id: C) -> Self::UnpinAllChatMessages
    where
        C: Into<Recipient>,
    {
        Self::UnpinAllChatMessages::new(self.clone(), payloads::UnpinAllChatMessages::new(chat_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn multipart_uploads_over_transport() {
        use crate::{
            payloads::SendPhotoSetters,
            requests::Request,
            types::{
                BusinessConnectionId, InputProfilePhotoAnimated, InputProfilePhotoStatic,
                InputSticker, InputStoryContent, InputStoryContentPhoto, InputStoryContentVideo,
                Seconds, StickerFormat, StoryId, SuggestedPostParameters,
            },
        };
        use std::{
            collections::HashMap,
            io::{Read, Write},
            net::TcpListener,
            sync::mpsc,
        };

        struct TempFileGuard(std::path::PathBuf);
        impl Drop for TempFileGuard {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
            }
        }

        fn parse_multipart_parts(headers: &str, body: &[u8]) -> HashMap<String, Vec<u8>> {
            let boundary = headers
                .lines()
                .find_map(|line| {
                    let (k, v) = line.split_once(':')?;
                    if !k.eq_ignore_ascii_case("content-type") {
                        return None;
                    }
                    v.split(';')
                        .find_map(|part| part.trim().strip_prefix("boundary="))
                        .map(str::to_owned)
                })
                .expect("missing multipart boundary");
            let delim = format!("--{boundary}").into_bytes();
            let mut parts = HashMap::new();
            let mut pos = 0;
            while let Some(rel_start) =
                body[pos..].windows(delim.len()).position(|w| w == delim.as_slice())
            {
                let part_start = pos + rel_start + delim.len();
                pos = part_start;
                if body[part_start..].starts_with(b"--") {
                    break;
                }
                let content_start = if body[part_start..].starts_with(b"\r\n") {
                    part_start + 2
                } else {
                    part_start
                };
                let Some(hdr_end_rel) =
                    body[content_start..].windows(4).position(|w| w == b"\r\n\r\n")
                else {
                    continue;
                };
                let part_headers =
                    String::from_utf8_lossy(&body[content_start..content_start + hdr_end_rel]);
                let data_start = content_start + hdr_end_rel + 4;
                let Some(next_delim_rel) =
                    body[data_start..].windows(delim.len()).position(|w| w == delim.as_slice())
                else {
                    continue;
                };
                let mut data_end = data_start + next_delim_rel;
                if body[data_start..data_end].ends_with(b"\r\n") {
                    data_end -= 2;
                }
                if let Some(name_start) = part_headers.find("name=\"") {
                    let name_rest = &part_headers[name_start + 6..];
                    if let Some(name_end) = name_rest.find('"') {
                        parts.insert(
                            name_rest[..name_end].to_owned(),
                            body[data_start..data_end].to_vec(),
                        );
                    }
                }
                pos = data_start + next_delim_rel;
            }
            parts
        }

        let story_json = serde_json::json!({
            "ok": true,
            "result": {
                "chat": { "id": 100, "first_name": "Alice", "type": "private" },
                "id": 7
            }
        })
        .to_string();
        let ok_true = r#"{"ok":true,"result":true}"#.to_owned();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (tx, rx) = mpsc::channel();
        let message_json = serde_json::json!({"ok":true,"result":{"message_id":7,"date":0,"chat":{"id":100,"type":"private","first_name":"Alice"},"text":"test"}}).to_string();
        let responses = vec![
            story_json.clone(),
            story_json.clone(),
            story_json.clone(),
            story_json,
            ok_true.clone(),
            ok_true.clone(),
            ok_true.clone(),
            ok_true,
            message_json,
        ];

        std::thread::spawn(move || {
            for response_body in responses {
                let (mut stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
                let mut data = Vec::new();
                let mut buf = [0u8; 4096];
                let header_end = loop {
                    let n = stream.read(&mut buf).unwrap();
                    assert!(n > 0);
                    data.extend_from_slice(&buf[..n]);
                    if let Some(pos) = data.windows(4).position(|w| w == b"\r\n\r\n") {
                        break pos + 4;
                    }
                };
                let headers = String::from_utf8_lossy(&data[..header_end]).into_owned();
                let req_line = headers.lines().next().unwrap().to_owned();
                let is_chunked = headers.lines().any(|line| {
                    line.split_once(':').is_some_and(|(k, v)| {
                        k.eq_ignore_ascii_case("transfer-encoding")
                            && v.to_ascii_lowercase().contains("chunked")
                    })
                });
                let raw_body = if is_chunked {
                    let mut cursor = header_end;
                    let mut decoded = Vec::new();
                    loop {
                        let line_end = loop {
                            if let Some(pos) = data[cursor..].windows(2).position(|w| w == b"\r\n")
                            {
                                break cursor + pos;
                            }
                            let n = stream.read(&mut buf).unwrap();
                            assert!(n > 0);
                            data.extend_from_slice(&buf[..n]);
                        };
                        let size_str = std::str::from_utf8(&data[cursor..line_end]).unwrap();
                        let size_hex = size_str.split(';').next().unwrap().trim();
                        let chunk_len = usize::from_str_radix(size_hex, 16).unwrap();
                        cursor = line_end + 2;
                        if chunk_len == 0 {
                            while data.len() < cursor + 2 {
                                let n = stream.read(&mut buf).unwrap();
                                if n == 0 {
                                    break;
                                }
                                data.extend_from_slice(&buf[..n]);
                            }
                            break;
                        }
                        while data.len() < cursor + chunk_len + 2 {
                            let n = stream.read(&mut buf).unwrap();
                            assert!(n > 0);
                            data.extend_from_slice(&buf[..n]);
                        }
                        decoded.extend_from_slice(&data[cursor..cursor + chunk_len]);
                        cursor += chunk_len + 2;
                    }
                    decoded
                } else {
                    let content_len: usize = headers
                        .lines()
                        .find_map(|line| {
                            let (k, v) = line.split_once(':')?;
                            k.eq_ignore_ascii_case("content-length")
                                .then(|| v.trim().parse().ok())?
                        })
                        .unwrap_or(0);
                    while data.len() < header_end + content_len {
                        let n = stream.read(&mut buf).unwrap();
                        assert!(n > 0);
                        data.extend_from_slice(&buf[..n]);
                    }
                    data[header_end..header_end + content_len].to_vec()
                };
                tx.send((req_line, headers, raw_body)).unwrap();

                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: \
                     {}\r\nConnection: close\r\n\r\n{}",
                    response_body.len(),
                    response_body
                );
                stream.write_all(reply.as_bytes()).unwrap();
                stream.flush().unwrap();
            }
        });

        let api_url = reqwest::Url::parse(&format!("http://{addr}/")).unwrap();
        let client =
            reqwest::Client::builder().timeout(std::time::Duration::from_secs(5)).build().unwrap();
        let bot = Bot::with_client("test-token", client).set_api_url(api_url);

        let unique =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let story_video_bytes = b"\x00\x01DISK_STORY_MP4\xff\xfe".to_vec();
        let story_video_path =
            std::env::temp_dir().join(format!("teloxide-story-vid-{unique}.mp4"));
        std::fs::write(&story_video_path, &story_video_bytes).unwrap();
        let _vid_guard = TempFileGuard(story_video_path.clone());

        let story_photo_bytes = b"\xff\xd8MEM_STORY_PHOTO\xd9".to_vec();
        let sticker_bytes = b"\x89PNG_REPLACE_STICKER\x00".to_vec();

        let post_req = bot.post_story(
            BusinessConnectionId("bc-1".to_owned()),
            InputStoryContent::Photo(InputStoryContentPhoto {
                photo: InputFile::memory(story_photo_bytes.clone()).file_name("story.jpg"),
            }),
            Seconds::from_seconds(21_600),
        );
        assert_eq!(post_req.send_ref().await.unwrap().id, StoryId(7));
        assert_eq!(post_req.send().await.unwrap().id, StoryId(7));

        let edit_req = bot.edit_story(
            BusinessConnectionId("bc-1".to_owned()),
            StoryId(7),
            InputStoryContent::Video(InputStoryContentVideo {
                video: InputFile::file(&story_video_path),
                duration: Some(5.0),
                cover_frame_timestamp: None,
                is_animation: Some(false),
            }),
        );
        assert_eq!(edit_req.send_ref().await.unwrap().id, StoryId(7));
        assert_eq!(edit_req.send().await.unwrap().id, StoryId(7));

        let replace_req = bot.replace_sticker_in_set(
            UserId(42),
            "my_pack",
            "old_file_id",
            InputSticker {
                sticker: InputFile::memory(sticker_bytes.clone()).file_name("new.png"),
                format: StickerFormat::Static,
                emoji_list: vec!["😀".to_owned()],
                mask_position: None,
                keywords: Vec::new(),
            },
        );
        assert_eq!(replace_req.send_ref().await.unwrap(), crate::types::True);
        assert_eq!(replace_req.send().await.unwrap(), crate::types::True);

        bot.set_my_profile_photo(InputProfilePhoto::Static(InputProfilePhotoStatic {
            photo: InputFile::memory(story_photo_bytes.clone()),
        }))
        .send_ref()
        .await
        .unwrap();
        bot.set_business_account_profile_photo(
            BusinessConnectionId("bc-1".to_owned()),
            InputProfilePhoto::Animated(InputProfilePhotoAnimated {
                animation: InputFile::file(&story_video_path),
                main_frame_timestamp: Some(1.5),
            }),
        )
        .await
        .unwrap();
        bot.send_photo(InputFile::file_id("photo".into()))
            .chat_id(ChatId(100))
            .suggested_post_parameters(SuggestedPostParameters { price: None, send_date: None })
            .await
            .unwrap();

        for _ in 0..2 {
            let (line, headers, body) = rx.recv().unwrap();
            assert!(line.starts_with("POST /bottest-token/PostStory "), "{line}");
            assert!(headers.to_ascii_lowercase().contains("multipart/form-data"));
            let parts = parse_multipart_parts(&headers, &body);
            let content: serde_json::Value =
                serde_json::from_slice(parts.get("content").unwrap()).unwrap();
            let attach = content["photo"].as_str().unwrap().strip_prefix("attach://").unwrap();
            assert_eq!(parts.get(attach), Some(&story_photo_bytes));
        }

        for _ in 0..2 {
            let (line, headers, body) = rx.recv().unwrap();
            assert!(line.starts_with("POST /bottest-token/EditStory "), "{line}");
            assert!(headers.to_ascii_lowercase().contains("multipart/form-data"));
            let parts = parse_multipart_parts(&headers, &body);
            let content: serde_json::Value =
                serde_json::from_slice(parts.get("content").unwrap()).unwrap();
            let attach = content["video"].as_str().unwrap().strip_prefix("attach://").unwrap();
            assert_eq!(parts.get(attach), Some(&story_video_bytes));
        }

        for _ in 0..2 {
            let (line, headers, body) = rx.recv().unwrap();
            assert!(line.starts_with("POST /bottest-token/ReplaceStickerInSet "), "{line}");
            assert!(headers.to_ascii_lowercase().contains("multipart/form-data"));
            let parts = parse_multipart_parts(&headers, &body);
            let sticker: serde_json::Value =
                serde_json::from_slice(parts.get("sticker").unwrap()).unwrap();
            let attach = sticker["sticker"].as_str().unwrap().strip_prefix("attach://").unwrap();
            assert_eq!(parts.get(attach), Some(&sticker_bytes));
        }

        for (method, kind, field, bytes) in [
            ("SetMyProfilePhoto", "static", "photo", story_photo_bytes),
            ("SetBusinessAccountProfilePhoto", "animated", "animation", story_video_bytes),
        ] {
            let (line, headers, body) = rx.recv().unwrap();
            assert!(line.starts_with(&format!("POST /bottest-token/{method} ")), "{line}");
            let parts = parse_multipart_parts(&headers, &body);
            let photo: serde_json::Value = serde_json::from_slice(&parts["photo"]).unwrap();
            assert_eq!(photo["type"], kind);
            let attach = photo[field].as_str().unwrap().strip_prefix("attach://").unwrap();
            assert_eq!(parts[attach], bytes);
        }
        let (_, headers, body) = rx.recv().unwrap();
        let parts = parse_multipart_parts(&headers, &body);
        assert_eq!(parts["suggested_post_parameters"], b"{}");
    }

    #[tokio::test]
    async fn all_siblings_use_their_telegram_route() {
        use std::{
            io::{BufRead, BufReader, Write},
            net::TcpListener,
            time::Duration,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let bot = Bot::new("route-token").set_api_url(
            format!("http://{}/prefix/", listener.local_addr().unwrap()).parse().unwrap(),
        );
        let server = std::thread::spawn(move || {
            for method in [
                "EditMessageLiveLocation",
                "EditMessageLiveLocation",
                "StopMessageLiveLocation",
                "StopMessageLiveLocation",
                "EditMessageText",
                "EditMessageText",
                "EditMessageCaption",
                "EditMessageCaption",
                "EditMessageMedia",
                "EditMessageMedia",
                "EditMessageWidgetData",
                "EditMessageWidgetData",
                "EditMessageReplyMarkup",
                "EditMessageReplyMarkup",
                "SendGift",
                "SendGift",
                "SetGameScore",
                "SetGameScore",
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                let mut headers = BufReader::new(&mut stream);
                let mut line = String::new();
                headers.read_line(&mut line).unwrap();
                assert_eq!(line, format!("POST /prefix/botroute-token/{method} HTTP/1.1\r\n"));
                loop {
                    line.clear();
                    if headers.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                }
                let body = r#"{"ok":false,"description":"Unauthorized"}"#;
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        let chat = ChatId(-1_000_000_000_001);
        let msg = MessageId(7);
        let user = UserId(42);
        let media = || {
            InputMedia::Photo(crate::types::InputMediaPhoto::new(InputFile::file_id("1".into())))
        };
        macro_rules! check {
            ($call:expr) => {
                assert!(matches!(
                    $call.await,
                    Err(crate::RequestError::Api(crate::ApiError::InvalidToken))
                ));
            };
        }
        tokio::time::timeout(Duration::from_secs(10), async {
            check!(bot.edit_message_live_location(chat, msg, 1.0, 2.0));
            check!(bot.edit_message_live_location_inline("inline", 1.0, 2.0));
            check!(bot.stop_message_live_location(chat, msg));
            check!(bot.stop_message_live_location_inline("inline"));
            check!(bot.edit_message_text(chat, msg));
            check!(bot.edit_message_text_inline("inline"));
            check!(bot.edit_message_caption(chat, msg));
            check!(bot.edit_message_caption_inline("inline"));
            check!(bot.edit_message_media(chat, msg, media()));
            check!(bot.edit_message_media_inline("inline", media()));
            check!(bot.edit_message_widget_data(chat, msg));
            check!(bot.edit_message_widget_data_inline("inline"));
            check!(bot.edit_message_reply_markup(chat, msg));
            check!(bot.edit_message_reply_markup_inline("inline"));
            check!(bot.send_gift(user, GiftId("gift".into())));
            check!(bot.send_gift_chat(chat, GiftId("gift".into())));
            check!(bot.set_game_score(user, 42, chat, msg));
            check!(bot.set_game_score_inline(user, 42, "inline"));
        })
        .await
        .unwrap();
        server.join().unwrap();
    }

    #[tokio::test]
    async fn second_send_does_not_hang_after_shared_reader_is_cancelled() {
        use crate::requests::Request;
        use std::time::Duration;
        let bot = Bot::new("test-token");
        let (reader, _writer) = tokio::io::duplex(128);
        let request = bot.set_chat_photo(ChatId(1), InputFile::read(reader));
        let mut first = Box::pin(request.send_ref());
        assert!(futures::poll!(&mut first).is_pending());
        drop(first);
        let result =
            tokio::time::timeout(Duration::from_secs(2), request.send_ref()).await.unwrap();
        assert!(
            matches!(result, Err(crate::RequestError::Io(error)) if error.kind() == std::io::ErrorKind::Interrupted)
        );
    }
}
