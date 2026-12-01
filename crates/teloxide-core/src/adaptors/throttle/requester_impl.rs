use std::sync::Arc;

use url::Url;

use crate::{
    adaptors::{
        throttle::{ChatIdHash, ThrottlingRequest},
        Throttle,
    },
    errors::AsResponseParameters,
    requests::{HasPayload, Requester},
    types::*,
};

macro_rules! f {
    ($m:ident $this:ident ($($arg:ident : $T:ty),*)) => {
        ThrottlingRequest {
            request: Arc::new($this.inner().$m($($arg),*)),
            chat_id: |p| (&p.payload_ref().chat_id).into(),
            worker: $this.queue.clone(),
        }
    };
}

macro_rules! f_optional_chat {
    ($m:ident $this:ident ($($arg:ident : $T:ty),*)) => {
        ThrottlingRequest {
            request: Arc::new($this.inner().$m($($arg),*)),
            // Telegram resolves the destination from the query when no receiver
            // was specified. Keep these requests in a shared bucket so they
            // still respect the global rate limit and retry behavior.
            chat_id: |p| {
                let payload = p.payload_ref();
                let chat_ignored = payload.ephemeral_message_parameters.as_ref().is_some_and(|params| {
                    params.receiver_user_id.is_none() && params.callback_query_id.is_some()
                });
                if chat_ignored {
                    ChatIdHash::Unknown
                } else {
                    payload.chat_id.as_ref().map_or(ChatIdHash::Unknown, Into::into)
                }
            },
            worker: $this.queue.clone(),
        }
    };
}

macro_rules! fty {
    ($T:ident) => {
        ThrottlingRequest<B::$T>
    };
}

macro_rules! fid {
    ($m:ident $this:ident ($($arg:ident : $T:ty),*)) => {
        $this.inner().$m($($arg),*)
    };
}

macro_rules! ftyid {
    ($T:ident) => {
        B::$T
    };
}

impl<B: Requester> Requester for Throttle<B>
where
    B::Err: AsResponseParameters + From<crate::RequestError>,

    B::SendWidget: Clone + Send + Sync + 'static,
    B::SendSharedWidget: Clone + Send + Sync + 'static,
    B::EditMessageWidgetData: Clone + Send + Sync + 'static,
    B::SendMessage: Clone + Send + Sync + 'static,
    B::SendRichMessage: Clone + Send + Sync + 'static,
    B::ForwardMessage: Clone + Send + Sync + 'static,
    B::ForwardMessages: Clone + Send + Sync + 'static,
    B::CopyMessage: Clone + Send + Sync + 'static,
    B::CopyMessages: Clone + Send + Sync + 'static,
    B::SendPhoto: Clone + Send + Sync + 'static,
    B::SendLivePhoto: Clone + Send + Sync + 'static,
    B::SendAudio: Clone + Send + Sync + 'static,
    B::SendDocument: Clone + Send + Sync + 'static,
    B::SendVideo: Clone + Send + Sync + 'static,
    B::SendAnimation: Clone + Send + Sync + 'static,
    B::SendVoice: Clone + Send + Sync + 'static,
    B::SendVideoNote: Clone + Send + Sync + 'static,
    B::SendPaidMedia: Clone + Send + Sync + 'static,
    B::SendMediaGroup: Clone + Send + Sync + 'static,
    B::SendLocation: Clone + Send + Sync + 'static,
    B::SendVenue: Clone + Send + Sync + 'static,
    B::SendContact: Clone + Send + Sync + 'static,
    B::SendPoll: Clone + Send + Sync + 'static,
    B::SendChecklist: Clone + Send + Sync + 'static,
    B::SendDice: Clone + Send + Sync + 'static,
    B::SendSticker: Clone + Send + Sync + 'static,
    B::SendInvoice: Clone + Send + Sync + 'static,
    B::SendGame: Clone + Send + Sync + 'static,
    B::CreateForumTopic: Clone + Send + Sync + 'static,
    B::EditForumTopic: Clone + Send + Sync + 'static,
    B::DeleteForumTopic: Clone + Send + Sync + 'static,
    B::PinChatMessage: Clone + Send + Sync + 'static,
    B::EditMessageText: Clone + Send + Sync + 'static,
    B::EditMessageCaption: Clone + Send + Sync + 'static,
    B::EditMessageMedia: Clone + Send + Sync + 'static,
    B::DeleteMessage: Clone + Send + Sync + 'static,
    B::DeleteMessages: Clone + Send + Sync + 'static,
{
    type Err = B::Err;

    requester_forward! {
        forward_message,
        forward_messages,
        copy_message,
        copy_messages,
        edit_message_widget_data,
        send_shared_widget,
        send_widget,
        send_paid_media,
        send_media_group,
        send_poll,
        send_checklist,
        send_dice,
        send_invoice,
        send_game,
        create_forum_topic,
        edit_forum_topic,
        delete_forum_topic,
        pin_chat_message,
        edit_message_text,
        edit_message_caption,
        edit_message_media,
        delete_message,
        delete_messages
        => f, fty
    }

    requester_forward! {
        send_message,
        send_rich_message,
        send_animation,
        send_audio,
        send_contact,
        send_document,
        send_live_photo,
        send_location,
        send_photo,
        send_sticker,
        send_venue,
        send_video,
        send_video_note,
        send_voice
        => f_optional_chat, fty
    }

    requester_forward! {
        get_me,
        get_chat_share_theme_backdrops,
        answer_widget_query,
        get_unique_gift,
        delete_business_account_gift,
        edit_message_widget_data_inline,
        edit_shared_widget_data,
        log_out,
        close,
        get_updates,
        set_webhook,
        delete_webhook,
        get_webhook_info,
        edit_message_live_location,
        edit_message_live_location_inline,
        stop_message_live_location,
        stop_message_live_location_inline,
        edit_message_checklist,
        edit_ephemeral_message_text,
        edit_ephemeral_message_caption,
        edit_ephemeral_message_media,
        edit_ephemeral_message_reply_markup,
        send_chat_action,
        set_message_reaction,
        get_user_profile_photos,
        set_user_emoji_status,
        get_file,
        kick_chat_member,
        ban_chat_member,
        unban_chat_member,
        restrict_chat_member,
        promote_chat_member,
        set_chat_administrator_custom_title,
        set_chat_member_tag,
        ban_chat_sender_chat,
        unban_chat_sender_chat,
        set_chat_permissions,
        export_chat_invite_link,
        create_chat_invite_link,
        edit_chat_invite_link,
        create_chat_subscription_invite_link,
        edit_chat_subscription_invite_link,
        revoke_chat_invite_link,
        set_chat_photo,
        delete_chat_photo,
        set_chat_title,
        set_chat_description,
        unpin_chat_message,
        unpin_all_chat_messages,
        leave_chat,
        get_chat,
        get_chat_administrators,
        get_chat_members_count,
        get_chat_member_count,
        get_chat_member,
        get_user_personal_chat_messages,
        set_chat_sticker_set,
        delete_chat_sticker_set,
        get_forum_topic_icon_stickers,
        close_forum_topic,
        reopen_forum_topic,
        unpin_all_forum_topic_messages,
        edit_general_forum_topic,
        close_general_forum_topic,
        reopen_general_forum_topic,
        hide_general_forum_topic,
        unhide_general_forum_topic,
        unpin_all_general_forum_topic_messages,
        answer_callback_query,
        get_user_chat_boosts,
        answer_guest_query,
        set_my_commands,
        get_business_connection,
        get_my_commands,
        set_my_settings,
        set_my_name,
        get_my_name,
        set_my_description,
        get_my_description,
        set_my_short_description,
        get_my_short_description,
        set_chat_menu_button,
        get_chat_menu_button,
        set_my_default_administrator_rights,
        get_my_default_administrator_rights,
        delete_my_commands,
        answer_inline_query,
        answer_web_app_query,
        save_prepared_inline_message,
        get_managed_bot_token,
        get_managed_bot_access_settings,
        set_managed_bot_access_settings,
        replace_managed_bot_token,
        save_prepared_keyboard_button,
        edit_message_text_inline,
        edit_message_caption_inline,
        edit_message_media_inline,
        edit_message_reply_markup,
        edit_message_reply_markup_inline,
        stop_poll,
        approve_suggested_post,
        decline_suggested_post,
        delete_ephemeral_message,
        delete_message_reaction,
        delete_all_message_reactions,
        get_sticker_set,
        get_custom_emoji_stickers,
        upload_sticker_file,
        create_new_sticker_set,
        add_sticker_to_set,
        set_sticker_position_in_set,
        delete_sticker_from_set,
        replace_sticker_in_set,
        set_sticker_set_thumbnail,
        set_custom_emoji_sticker_set_thumbnail,
        set_sticker_set_title,
        delete_sticker_set,
        set_sticker_emoji_list,
        set_sticker_keywords,
        set_sticker_mask_position,
        get_available_gifts,
        send_message_draft,
        send_rich_message_draft,
        send_gift,
        send_gift_chat,
        gift_premium_subscription,
        verify_user,
        verify_chat,
        remove_user_verification,
        remove_chat_verification,
        read_business_message,
        delete_business_messages,
        set_business_account_name,
        set_business_account_username,
        set_business_account_bio,
        set_business_account_profile_photo,
        remove_business_account_profile_photo,
        set_business_account_gift_settings,
        get_business_account_star_balance,
        transfer_business_account_stars,
        get_business_account_gifts,
        get_user_gifts,
        get_user_profile_audios,
        get_chat_gifts,
        set_my_profile_photo,
        remove_my_profile_photo,
        convert_gift_to_stars,
        upgrade_gift,
        transfer_gift,
        repost_story,
        post_story,
        edit_story,
        delete_story,
        answer_shipping_query,
        create_invoice_link,
        answer_pre_checkout_query,
        get_my_star_balance,
        get_star_transactions,
        refund_star_payment,
        edit_user_star_subscription,
        set_passport_data_errors,
        set_game_score,
        set_game_score_inline,
        approve_chat_join_request,
        decline_chat_join_request,
        answer_chat_join_request_query,
        send_chat_join_request_web_app,
        get_game_high_scores
        => fid, ftyid
    }
}

download_forward! {
    B
    Throttle<B>
    { this => this.inner() }
}
