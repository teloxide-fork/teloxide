use crate::{payloads, requests::MultipartPayload, types::*};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};

fn exact<T: Serialize + DeserializeOwned>(fixture: &Value) -> T {
    let value: T = serde_json::from_value(fixture.clone()).unwrap();
    assert_eq!(serde_json::to_value(&value).unwrap(), *fixture);
    value
}

fn chat() -> Value {
    json!({"type":"private","id":1,"first_name":"Test","last_name":null,"username":null})
}

fn user(id: u64) -> Value {
    json!({"id":id,"is_bot":false,"first_name":"Test"})
}

fn message() -> Value {
    json!({"message_id":1,"date":2,"chat":chat()})
}

#[test]
fn large_direct_topic_and_money() {
    let mut fixture = message();
    fixture["direct_messages_topic"] = json!({"topic_id":5_000_000_000_i64});
    let actual = exact::<Message>(&fixture);
    assert_eq!(actual.direct_messages_topic.unwrap().topic_id, TopicId(5_000_000_000));

    let amount = 5_000_000_000_u64;
    exact::<Invoice>(&json!({"title":"Order","description":"Test","start_parameter":"test",
        "currency":"IDR","total_amount":amount}));
    exact::<SuccessfulPayment>(&json!({"currency":"IDR","total_amount":amount,
        "invoice_payload":"test","telegram_payment_charge_id":"tg","provider_payment_charge_id":"provider","order_info":{}}));
    exact::<PreCheckoutQuery>(&json!({"id":"query","from":user(1),"currency":"IDR",
        "total_amount":amount,"invoice_payload":"test","order_info":{}}));
    exact::<RefundedPayment>(&json!({"currency":"XTR","total_amount":amount,
        "invoice_payload":"test","telegram_payment_charge_id":"tg"}));
    exact::<LabeledPrice>(&json!({"label":"Order","amount":amount}));
    exact::<SuggestedPostPaid>(&json!({"currency":"TON","amount":amount}));
    exact::<StarAmount>(&json!({"amount":-5_000_000_000_i64}));
}

#[test]
fn passport_discriminators_have_exact_wire_shapes() {
    let file = json!({"file_id":"file","file_unique_id":"unique","file_date":1,"file_size":10});
    for (kind, mut fields) in [
        ("personal_details", json!({"data":"encrypted"})),
        ("passport", json!({"data":"encrypted","front_side":file})),
        ("driver_license", json!({"data":"encrypted","front_side":file,"reverse_side":file})),
        (
            "identity_card",
            json!({"data":"encrypted","front_side":file,"reverse_side":file,"selfie":file}),
        ),
        ("internal_passport", json!({"data":"encrypted","front_side":file})),
        ("address", json!({"data":"encrypted"})),
        ("utility_bill", json!({"files":[file]})),
        ("bank_statement", json!({"files":[file]})),
        ("rental_agreement", json!({"files":[file]})),
        ("passport_registration", json!({"files":[file]})),
        ("temporary_registration", json!({"files":[file]})),
        ("phone_number", json!({"phone_number":"+1234"})),
        ("email", json!({"email":"test@example.org"})),
    ] {
        fields["type"] = kind.into();
        fields["hash"] = "hash".into();
        exact::<EncryptedPassportElement>(&fields);
    }
    assert!(serde_json::from_value::<EncryptedPassportElement>(
        json!({"hash":"hash","data":"encrypted"})
    )
    .is_err());
}

#[test]
fn actor_keys_and_dummy_user_are_handled() {
    let empty = json!({"chat":chat(),"message_id":1,"date":2,"old_reaction":[],"new_reaction":[]});
    assert!(serde_json::from_value::<MessageReactionUpdated>(empty.clone()).is_err());
    let mut fixture = empty.clone();
    fixture["user"] = user(1);
    assert!(exact::<MessageReactionUpdated>(&fixture).actor.is_user());
    let mut fixture = empty;
    fixture["actor_chat"] = chat();
    assert!(exact::<MessageReactionUpdated>(&fixture).actor.is_chat());
    let mut with_dummy = fixture.clone();
    with_dummy["user"] = json!({"id":136817688,"is_bot":true,"first_name":"Channel Bot"});
    let value: MessageReactionUpdated = serde_json::from_value(with_dummy).unwrap();
    assert_eq!(serde_json::to_value(value).unwrap(), fixture);

    let empty = json!({"poll_id":"poll","option_ids":[],"option_persistent_ids":[]});
    assert!(serde_json::from_value::<PollAnswer>(empty.clone()).is_err());
    let mut fixture = empty.clone();
    fixture["user"] = user(1);
    assert!(exact::<PollAnswer>(&fixture).voter.is_user());
    let mut fixture = empty;
    fixture["voter_chat"] = chat();
    assert!(exact::<PollAnswer>(&fixture).voter.is_chat());
}

#[test]
fn inherited_permissions_and_explicit_false_are_distinct() {
    let mut fixture = json!({"can_send_messages":true,"can_pin_messages":true});
    let inherited: ChatPermissions = serde_json::from_value(fixture.clone()).unwrap();
    for key in ["can_manage_topics", "can_edit_tag", "can_react_to_messages"] {
        fixture[key] = true.into();
    }
    assert_eq!(serde_json::to_value(inherited).unwrap(), fixture);
    for key in ["can_manage_topics", "can_edit_tag", "can_react_to_messages"] {
        fixture[key] = false.into();
    }
    let explicit = exact::<ChatPermissions>(&fixture);
    assert!(
        !explicit.can_manage_topics()
            && !explicit.can_edit_tag()
            && !explicit.can_react_to_messages()
    );
}

#[test]
fn live_period_and_percentage_use_numeric_wire_forms() {
    let duration = exact::<LivePeriod>(&json!(900));
    assert_eq!(duration, LivePeriod::from(Seconds::from_seconds(900)));
    assert_eq!(exact::<LivePeriod>(&json!(2_147_483_647_u32)), LivePeriod::Indefinite);
    exact::<Percentage>(&json!(100));
    assert!(serde_json::from_value::<Percentage>(json!(101)).is_err());
}

#[test]
fn no_content_unknown_content_and_invalid_known_content_are_distinct() {
    let mut fixture = message();
    assert!(matches!(exact::<Message>(&fixture).kind, MessageKind::Empty {}));
    fixture["future_content"] = json!({"nested":["value"]});
    assert!(matches!(exact::<Message>(&fixture).kind, MessageKind::Unknown(_)));
    fixture["animation"] = json!(false);
    fixture["document"] = json!({"file_id":"file","file_unique_id":"unique"});
    assert!(serde_json::from_value::<Message>(fixture).is_err());
    let mut fixture = message();
    fixture["new_chat_members"] = json!(null);
    assert!(serde_json::from_value::<Message>(fixture).is_err());
}

#[test]
fn paid_media_keeps_caption_and_metadata() {
    let mut fixture = message();
    fixture["paid_media"] = json!({"star_count":10,"paid_media":[]});
    fixture["caption"] = json!("Hello");
    fixture["caption_entities"] = json!([{"type":"bold","offset":0,"length":5}]);
    fixture["show_caption_above_media"] = true.into();
    let actual = exact::<Message>(&fixture);
    assert_eq!(actual.caption(), Some("Hello"));
    assert_eq!(actual.caption_entities().unwrap()[0].kind, MessageEntityKind::Bold);
    assert!(actual.show_caption_above_media());
}

#[test]
fn file_sizes_and_unknown_gift_origin_round_trip() {
    for size in [None, Some(5_000_000_000_u64)] {
        let mut fixture = json!({"file_id":"file","file_unique_id":"unique"});
        if let Some(size) = size {
            fixture["file_size"] = size.into();
        }
        assert_eq!(exact::<FileMeta>(&fixture).size, size);
        fixture["width"] = 1.into();
        fixture["height"] = 1.into();
        fixture["duration"] = 10.into();
        assert_eq!(exact::<LivePhoto>(&fixture).file_size, size);
    }
    assert_eq!(
        exact::<UniqueGiftOrigin>(&json!("future_origin")),
        UniqueGiftOrigin::Unknown("future_origin".into())
    );
}

#[test]
fn inaccessible_callback_query_round_trips() {
    let mut message = message();
    message["date"] = 0.into();
    let callback = exact::<CallbackQuery>(
        &json!({"id":"cb","from":user(1),"message":message,"chat_instance":"test","data":"payload"}),
    );
    assert!(matches!(callback.message, Some(MaybeInaccessibleMessage::Inaccessible(_))));
}

#[test]
fn entity_offsets_are_checked_in_both_directions() {
    for (offset, length, error) in [
        (usize::MAX, 1, MessageEntityParseError::Overflow),
        (0, 3, MessageEntityParseError::OutOfBounds),
        (3, 0, MessageEntityParseError::OutOfBounds),
        (0, 1, MessageEntityParseError::SurrogateBoundary),
        (1, 1, MessageEntityParseError::SurrogateBoundary),
    ] {
        let entities = [MessageEntity::bold(offset, length)];
        assert_eq!(MessageEntityRef::try_parse("😀", &entities).unwrap_err(), error);
        assert!(MessageEntityRef::parse("😀", &entities).is_empty());
    }
    let entities = [MessageEntity::bold(0, 2), MessageEntity::bold(2, 0)];
    let parsed = MessageEntityRef::try_parse("😀", &entities).unwrap();
    assert_eq!(parsed[0].text(), "😀");
    assert_eq!(parsed[1].text(), "");
}

#[test]
fn poll_media_is_read_instead_of_discarded() {
    for media in [
        json!({"type":"animation","media":"file-id"}),
        json!({"type":"link","url":"https://example.org/"}),
        json!({"type":"live_photo","media":"file-id","photo":"https://example.org/photo"}),
        json!({"type":"location","latitude":1.0,"longitude":2.0}),
        json!({"type":"photo","media":"file-id"}),
        json!({"type":"sticker","media":"file-id"}),
        json!({"type":"venue","latitude":1.0,"longitude":2.0,"title":"Place","address":"Road"}),
        json!({"type":"video","media":"file-id","cover":"https://example.org/cover"}),
    ] {
        exact::<InputPollOption>(&json!({"text":"Answer","media":media}));
    }
    let err = serde_json::from_value::<InputPollOption>(
        json!({"text":"Answer","media":{"type":"photo","media":"attach://file"}}),
    )
    .unwrap_err();
    assert!(err.to_string().contains("multipart attachment"));

    let upload = || InputMediaPhoto::new(InputFile::memory("upload"));
    let option = || InputPollOption::new("Answer").media(InputPollOptionMedia::Photo(upload()));
    let left = option();
    let right = option();
    assert_ne!(serde_json::to_value(&left).unwrap(), serde_json::to_value(&right).unwrap());
    assert_eq!(left, right);
    let rich = || InputRichMessage {
        html: None,
        markdown: None,
        is_rtl: None,
        skip_entity_detection: None,
        blocks: None,
        media: Some(vec![InputRichMessageMedia::new("file", InputRichMedia::Photo(upload()))]),
    };
    let left = rich();
    let right = rich();
    assert_ne!(serde_json::to_value(&left).unwrap(), serde_json::to_value(&right).unwrap());
    assert_eq!(left, right);
}

#[test]
fn multipart_video_cover_matches_wire_references() {
    fn check<P: Serialize + MultipartPayload>(mut payload: P, pointer: &str) {
        let serialized = serde_json::to_value(&payload).unwrap();
        let media = serialized.pointer(pointer).unwrap();
        let expected: Vec<_> = ["media", "thumbnail", "cover"]
            .map(|key| media[key].as_str().unwrap().strip_prefix("attach://").unwrap().to_owned())
            .into();
        let mut copied = Vec::new();
        payload.copy_files(&mut |file| copied.push(file.id().to_owned()));
        assert_eq!(copied, expected);
        let mut moved = Vec::new();
        payload.move_files(&mut |file| moved.push(file.id().to_owned()));
        assert_eq!(moved, expected);
    }
    let media = || {
        InputMediaVideo::new(InputFile::memory("video"))
            .thumbnail(InputFile::memory("thumbnail"))
            .cover(InputFile::memory("cover"))
    };
    check(
        payloads::EditMessageMedia::new(ChatId(1), MessageId(1), InputMedia::Video(media())),
        "/media",
    );
    check(payloads::SendMediaGroup::new(ChatId(1), [InputGroupMedia::Video(media())]), "/media/0");
    let media = InputPaidMediaVideo::new(InputFile::memory("video"))
        .thumbnail(InputFile::memory("thumbnail"))
        .cover(InputFile::memory("cover"));
    check(
        payloads::SendPaidMedia::new(ChatId(1), 10, [InputPaidMedia::Video(Box::new(media))]),
        "/media/0",
    );
}

#[test]
fn keyboard_shorthand_and_any_poll_are_accepted() {
    let keyboard: KeyboardMarkup =
        serde_json::from_value(json!({"keyboard":[["Text",{"text":"Poll","request_poll":{}}]]}))
            .unwrap();
    assert_eq!(keyboard.keyboard[0][0], KeyboardButton::new("Text"));
    exact::<KeyboardButtonPollType>(&json!({}));
    assert_eq!(
        keyboard.keyboard[0][1].request,
        Some(ButtonRequest::Poll(KeyboardButtonPollType::Any))
    );
    exact::<KeyboardButtonPollType>(&json!({"type":"quiz"}));
}

#[test]
fn active_usernames_are_common_chat_info() {
    for (kind, extra) in [
        ("private", json!({"first_name":"Test"})),
        ("channel", json!({"title":"Test"})),
        ("supergroup", json!({"title":"Test"})),
    ] {
        let mut fixture = json!({"id":1,"type":kind,"active_usernames":["test"],"max_reaction_count":5,
            "accepted_gift_types":{"unlimited_gifts":false,"limited_gifts":false,"unique_gifts":false,"premium_subscription":false,"gifts_from_channels":false}});
        fixture.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        let chat: ChatFullInfo = serde_json::from_value(fixture).unwrap();
        assert_eq!(chat.active_usernames.as_deref(), Some(&["test".to_owned()][..]));
        assert_eq!(serde_json::to_value(chat).unwrap()["active_usernames"], json!(["test"]));
    }
}

#[test]
fn updates_and_poll_options_visit_extra_users() {
    let update =
        exact::<Update>(&json!({"update_id":1,"managed_bot":{"user":user(1),"bot":user(2)}}));
    assert_eq!(update.mentioned_users().map(|user| user.id.0).collect::<Vec<_>>(), [1, 2]);
    let update = exact::<Update>(
        &json!({"update_id":1,"chat_join_request":{"chat":chat(),"from":user(3),"user_chat_id":3,"date":2}}),
    );
    assert_eq!(update.mentioned_users().map(|user| user.id.0).collect::<Vec<_>>(), [3]);
    let mut message = message();
    message["sender_business_bot"] = user(4);
    message["guest_bot_caller_user"] = user(5);
    message["poll"] = json!({"id":"poll","question":"Question","options":[{
        "persistent_id":"id","text":"answer","voter_count":0,"added_by_user":user(6)}],
        "total_voter_count":0,"is_closed":false,"is_anonymous":false,"type":"regular",
        "allows_multiple_answers":false,"allows_revoting":false});
    let message: Message = serde_json::from_value(message).unwrap();
    assert_eq!(message.mentioned_users().map(|user| user.id.0).collect::<Vec<_>>(), [4, 5, 6]);
}
