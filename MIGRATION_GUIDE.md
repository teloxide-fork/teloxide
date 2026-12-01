This document describes breaking changes of `teloxide` crate, as well as the ways to update code.
Note that the list of required changes is not fully exhaustive and it may lack something in rare cases.

## 0.19 -> 0.20

### General

- [**BC**] Update your Rust toolchain to 1.94 or newer.
- [**BC**] Since `teloxide-fork` 0.19.1, dispatcher types come from `dptree-fork`, not upstream `dptree`. Use `teloxide::dptree`, or change your direct dependency to `dptree = { package = "dptree-fork", version = "0.8" }`. Imports can still use the name `dptree`.
- [**BC**] `dptree-fork` 0.8 checks handler trees more strictly: a dependency produced inside one `branch` (or only on some paths) no longer satisfies later siblings, and branches that can never run are rejected when the tree is built. Provide such dependencies before branching. Replace `DependencyMap` equality with `same_types()`.
- [**BC**] SQLite and PostgreSQL dialogue storages now use SQLx 0.9. If your code uses SQLx types exposed by storage errors or shares its bundled SQLite dependency, update your dependencies to match. Storage features only enable their own database backend: enable a feature for each backend you use.

### Dispatcher

The dispatcher now limits the total number of queued and running updates, including updates without a distribution key. The limit defaults to `worker_queue_size`. Set `DispatcherBuilder::max_pending_updates(n)` to tune this bound independently of each worker queue. Handlers must not rely on more than `n` later updates starting while they are still running.

### Webhooks

- `axum_no_setup` no longer accepts an unset secret by default. Supply the same token to `Options::secret_token` that you used when registering with Telegram (or call `get_or_gen_secret_token` before manual registration). Only use `Options::without_secret_token_check()` if requests are authenticated upstream. [**BC**]
- `webhooks::axum` now returns `AxumWebhookError<R::Err>`. Handle `Bind(std::io::Error)` and `SetWebhook(R::Err)`, or propagate the wrapper. `axum_to_router` still reports only the requester error. [**BC**]
- With `webhooks-axum` enabled, replace `Options` struct literals with `Options::new(address, url)` followed by builders or public field assignments. Without that feature, literals must set the new `allowed_updates` and `queue_capacity` fields; using `Options::new` works in both cases. [**BC**]

### Dialogues and storages

- [**BC**] Dialogue storage CRUD methods now take `DialogueKey`. For ordinary chats, pass `chat_id.into()`; for business chats use `DialogueKey::business(chat_id, business_connection_id)`. `Dialogue::new(storage, chat_id)` still works for ordinary chats. Use `Dialogue::key()` for the full key in handlers. Custom `GetChatId` implementations may override `dialogue_key()` to supply the business scope. Callbacks on inaccessible messages no longer enter dialogues because Telegram does not provide enough information to determine the correct scope.
- [**BC**] Custom `Storage` implementations must provide `get_or_insert_dialogue` using insert-if-absent (or another atomic read/initialize operation) and return the resulting state. Only opt into replacing deserialization failures when requested and when the unreadable value has not changed. Other read errors no longer reset the dialogue in `TELOXIDE_DIALOGUE_BEHAVIOUR=default` mode.
- [**BC**] Import `dispatching::dialogue::StorageKeys` for `store.keys()`, now returning full `DialogueKey` values with a backend-only error. Custom storages can implement this separate optional trait. Enumerate on the concrete storage (or on `TraceStorage`) before erasing its type with `Storage::erase()`, which now requires the dialogue state to be `'static`.
- [**BC**] SQLite and PostgreSQL automatically migrate the legacy `teloxide_dialogues` table on open, keeping existing rows under the ordinary-chat key. The PostgreSQL role must be able to alter that table. Stop older bot versions before migrating because they cannot use the new schema. Redis leaves numeric ordinary-chat keys untouched and uses `teloxide:dialogue:business:<chat_id>:<connection_id>` for business dialogues; reserve that namespace. Legacy state previously shared by ordinary and business chats cannot be automatically attributed to a specific connection; if you know the owner, copy it to the corresponding business key before serving business updates.
- [**BC**] `iter_star_transactions()` yields `Result<StarTransaction, Requester::Err>`. Use `TryStreamExt` (e.g. `try_collect`), or handle each yielded error explicitly. The stream ends after its first request error or an empty page.

### Other teloxide changes

- Handle the new `AllowedUpdate::Subscription` variant in exhaustive matches [**BC**]. Use `Update::filter_subscription()` to handle `BotSubscriptionUpdated` events.
- Tracing wrappers preserve the wrapped handler's dependency signature. Supply the handler's and the span function's required dependencies when constructing the dispatcher [**BC**].
- `Renderer::as_html()` and `Renderer::as_markdown()` escape literal text even without formatting entities. Pass raw text and avoid escaping the returned markup again [**BC**].
- Derived `BotCommands::bot_commands()` now returns unprefixed names and omits names Telegram cannot register. Descriptions are trimmed and capped at 256 characters; missing or shorter-than-three-character descriptions fall back to the command name (or `Run NAME` for short names). Use the existing prefix for custom parsing; Telegram's menu still sends `/` commands [**BC**].

### teloxide-core

- [**BC**] `set_my_profile_photo` and `set_business_account_profile_photo` return `MultipartRequest`, not `JsonRequest`.
- [**BC**] Pass `ChatId` to `set_game_score` and use `Seconds::from_seconds(value)` with the `send_poll` `open_period` setter. Widen typed invoice tips and Telegram-Star amounts in affected requests to `u64`.
- [**BC**] Both `Bot::download_file_stream` and `net::download_file_stream` now yield `DownloadError` rather than raw reqwest errors. Use `DownloadError::Network` or `DownloadError::Io` when matching errors. The lower-level helper accepts only relative Telegram file paths; `Bot` reads local absolute paths for loopback API servers.
- [**BC**] Match malformed responses with `RequestError::InvalidJson(error)` and use `error.raw_preview()` only when it is safe to inspect the response. Do not rely on `Display` or `Debug` to print it.
- [**BC**] `Throttle::limits().await` and `Throttle::set_limits(...).await` now return a `Result`. Handle `RequestError::ThrottleWorkerStopped` and `ThrottleQueueFull` when sending throttled requests. Custom requester error types used with `Throttle` must support `From<RequestError>`.
- [**BC**] `ChatId(0)` is no longer classified as a user and `UserId::MIN` is now 1. Use `Option` rather than a zero ID to represent a missing user.
- [**BC**] The requester passed to `.erase()` or `ErasedRequester::new()` must now be `Send + Sync`. The erased requester can be shared between threads; its individual erased requests are still local.

- [**BC**] Construct `TopicId` with an `i64`. Payment amounts and invoice prices/tips use `u64`; signed `StarAmount::amount` uses `i64`.
- [**BC**] `FileMeta::size` and `LivePhoto::file_size` are `Option<u64>`; check for `None` instead of comparing against `u32::MAX`.
- [**BC**] Match `EncryptedPassportElementKind::TemporaryRegistration` and handle `Option<PassportFile>` when reading a document's selfie. Stored JSON must include the Bot API `type` discriminator.
- [**BC**] Add a `MessageKind::Unknown(value)` arm to exhaustive matches. Malformed known message content now fails to deserialize rather than looking empty. When constructing `MediaPaid`, supply its caption fields (`None`, `vec![]`, and `false` if unused).
- [**BC**] `InputPollOption` now implements `PartialEq`, not `Eq` or `Hash`. Use a separate stable key when storing options in a hash collection.
- [**BC**] Match `InlineKeyboardButtonKind::Unknown(value)` and `UniqueGiftOrigin::Unknown(name)` to access their preserved payloads.
- [**BC**] Read `active_usernames` directly from `ChatFullInfo` instead of the supergroup variant.

## 0.18 -> 0.19

### teloxide

`ErrorHandler::handle_error` and error-handler closures now take a second `DependencyMap` argument with the dispatcher's dependencies (it may be empty). Custom handlers must accept it:

```diff
-async fn report_error(error: RequestError) {
+async fn report_error(error: RequestError, deps: DependencyMap) {
```

### teloxide-core

`post_story`, `edit_story`, and `replace_sticker_in_set` now return multipart requests. In explicit request type annotations, replace `JsonRequest` with `MultipartRequest` for these methods. Handle the new fallback variants in exhaustive matches on `MessageEntityKind`, `InlineKeyboardButtonKind`, `ButtonStyle`, and `UniqueGiftOrigin`.

Bot API 10.4 makes `chat_id` optional on `send_message`, `send_rich_message`, `send_animation`, `send_audio`, `send_contact`, `send_document`, `send_live_photo`, `send_location`, `send_photo`, `send_sticker`, `send_venue`, `send_video`, `send_video_note`, and `send_voice`. Move the chat from the constructor to the `.chat_id(...)` setter (available via `prelude::*`). These payloads now store `Option<Recipient>`.

```diff
-bot.send_message(chat_id, "Hello").await?;
+bot.send_message("Hello").chat_id(chat_id).await?;
```

You still need a chat for normal sends. To reply ephemerally to a callback query, use `EphemeralMessageParameters::from_callback_query(query_id)` and omit the chat and recipient. If you construct `EphemeralMessageParameters` directly, wrap an explicit `receiver_user_id` in `Some(...)`; `EphemeralMessageParameters::new(user_id)` is unchanged.

`ChatFullInfo`, `TextQuote`, and `ReplyParameters` now have additional optional fields. Set the new fields to `None` in exhaustive struct literals if unused. Update exhaustive matches for the new widget, TON, rich text, and service message variants.

Bot API 10.5 returns `BotFullInfo` from `get_me` (the dispatcher also provides it to handlers). `Me` is an alias, but it no longer wraps or dereferences to `User`. Access `id`, `first_name`, and `username` directly instead of through `.user`; `username()`, `mention()`, and `tme_url()` now return `Option` and fall back to an active username if there is no primary one. Bot-only settings formerly in `User` now live on `BotFullInfo`; remove those fields from `User` struct literals.

Expandable rich quotations now contain `blocks` rather than `text`. For a text-only quotation, wrap the text in a paragraph:

```diff
-InputRichBlockExpandableBlockQuotation::new(text)
+InputRichBlockExpandableBlockQuotation::new(vec![
+    InputRichBlock::Paragraph(InputRichBlockParagraph::new(text)),
+])
```

For received quotations, inspect `RichBlockExpandableBlockQuotation::blocks`; the type no longer implements `Eq` or `Hash`. When constructing `WriteAccessAllowed` directly, set `inviter: None` if there is no bot-owner invitation.

## 0.17 -> 0.18

### teloxide

`MessageFilterExt::filter_reply_to_message` now provides the replied-to message as the `teloxide::dispatching::ReplyToMessage` newtype instead of a plain `Message` (which used to override the original message). Both are now available:

```diff
-async fn handler(bot: Bot, replied: Message) -> ResponseResult<()> {
+async fn handler(bot: Bot, msg: Message, ReplyToMessage(replied): ReplyToMessage) -> ResponseResult<()> {
```

### teloxide-core

TBA 10.3 replaced the `receiver_user_id` and `callback_query_id` parameters on ephemeral-message send methods with `EphemeralMessageParameters`:

```rust
// Before (Bot API 10.2)
bot.send_message(chat_id, "text").receiver_user_id(user_id).callback_query_id(query_id);

// After (Bot API 10.3)
bot.send_message(chat_id, "text").ephemeral_message_parameters(
    EphemeralMessageParameters::new(user_id).callback_query_id(query_id),
);
```

TBA 10.2 made the `message_id` field of `ReplyParameters` optional (`Option<MessageId>`, previously `MessageId`), since a reply can now instead identify an ephemeral message via the new `ephemeral_message_id` field. Exactly one of `message_id`/`ephemeral_message_id` must be set. The `ReplyParameters::new(message_id)` constructor is unaffected and still takes a plain `MessageId`; only code that reads the `message_id` field directly, or constructs `ReplyParameters` with struct-literal syntax, needs to change:

```diff
-let id: MessageId = reply_parameters.message_id;
+let id: Option<MessageId> = reply_parameters.message_id;

-ReplyParameters { message_id, ..ReplyParameters::default() }
+ReplyParameters { message_id: Some(message_id), ..ReplyParameters::default() }
```

Bot API 10.3 makes the `text` parameter of `edit_ephemeral_message_text` optional, because an `InputRichMessage` can be supplied instead. Set text with the builder rather than passing it to the constructor:

```diff
-bot.edit_ephemeral_message_text(chat_id, user_id, message_id, "new text").await?;
+bot.edit_ephemeral_message_text(chat_id, user_id, message_id).text("new text").await?;
```

Because it now carries `InputRichMessage`, `EditEphemeralMessageText` no longer derives `PartialEq`, `Eq`, or `Hash`, matching the existing guidance for rich-message payloads.

The same corrected TBA 10.2 metadata makes `InputRichBlockMap::{zoom, width, height}` optional. Struct literals must wrap supplied values in `Some(...)`; the existing `InputRichBlockMap::new(location, zoom, width, height)` constructor remains compatible, while `InputRichBlockMap::without_dimensions(location, zoom)` omits the dimensions:

```diff
 InputRichBlockMap {
     location,
-    zoom,
-    width,
-    height,
+    zoom: Some(zoom),
+    width: Some(width),
+    height: Some(height),
     caption: None,
 }
```

TBA 10.2's rich-message input (`InputRichMessage`) can now carry structured `blocks`/`media` content in addition to `html`/`markdown`. Because of this:
- `InputRichMessage` and `InputMessageContentRichMessage` no longer derive `Eq`/`Hash` (they still derive `PartialEq`).
- `EditMessageText`, `EditMessageTextInline`, `SendRichMessage`, and `SendRichMessageDraft` no longer derive `PartialEq`, `Eq`, or `Hash` at all (matching how `InputMedia`-carrying payloads already behave).

Code that compared these values for equality, or used them as `HashMap`/`HashSet` keys, needs to be updated to avoid relying on those traits.

TBA 10.1 made the `text` parameter of `edit_message_text`/`edit_message_text_inline` optional, since a message can now instead be edited with a `rich_message` (`InputRichMessage`). Because of this, `text` is no longer a positional constructor argument and must be set via the `.text(...)` builder method:

```diff
-bot.edit_message_text(chat_id, message_id, "new text").await?;
+bot.edit_message_text(chat_id, message_id).text("new text").await?;

-bot.edit_message_text_inline(inline_message_id, "new text").await?;
+bot.edit_message_text_inline(inline_message_id).text("new text").await?;
```

Note that `teloxide::sugar::bot::BotMessagesExt::edit_text` was already updated internally and needs no changes from library users of that sugar API; only direct `Requester::edit_message_text`/`edit_message_text_inline` callers are affected.

TBA 9.3 replaced the `last_resale_star_count` field of `UniqueGiftInfo` with `last_resale_currency` and `last_resale_amount`:

```diff
-let price = unique_gift_info.last_resale_star_count;
+let currency = unique_gift_info.last_resale_currency;
+let amount = unique_gift_info.last_resale_amount;
```

TBA 9.3 made the `gift_id` field of `UniqueGift` required (it was not present on the struct before):

```diff
-// `gift_id` did not exist before
+let gift_id = unique_gift.gift_id;
```

TBA 9.3 replaced the `exclude_limited` parameter of `get_business_account_gifts` with `exclude_limited_upgradable` and `exclude_limited_non_upgradable`:

```diff
-bot.get_business_account_gifts(business_connection_id).exclude_limited(true)
+bot.get_business_account_gifts(business_connection_id)
+    .exclude_limited_upgradable(true)
+    .exclude_limited_non_upgradable(true)
```

## 0.16 -> 0.17

### teloxide

TBA removed `hide_url` field from `InlineQueryResultArticle`. Just don't pass the url instead:

```diff
InlineQueryResultArticle::new(
    "01".to_string(),
    "DuckDuckGo Search".to_string(),
    InputMessageContent::Text(InputMessageContentText::new(format!(
        "https://duckduckgo.com/?q={}",
        q.query
    ))),
)
-.url("https://duckduckgo.com/about".parse().unwrap())
-.hide_url(true)
```

`create_forum_topic` was fixed to only require `chat_id` and `name`, making `icon_color` and `icon_custom_emoji_id` optional

```diff
-bot.create_forum_topic(chat_id, name, icon_color, icon_custom_emoji_id).await
+bot.create_forum_topic(chat_id, name)
+.icon_color(icon_color)
+.icon_custom_emoji_id(icon_custom_emoji_id)
+.await
```

`TransactionPartnerUser` was reworked to have a `kind` field. To access the fields you had you need to call an appropriate getter

```diff
-let invoice_payload = transaction_partner_user.invoice_payload;
+let invoice_payload = transaction_partner_user.invoice_payment().unwrap().invoice_payload;

-let gift = transaction_partner_user.gift;
+let gift = transaction_partner_user.gift_purchase().unwrap().gift;
```

## 0.15 -> 0.16

### teloxide

A lot of previously `String` type ids got their own types. To easily convert into them you can just add `.into()`

```diff
-InputFile::file_id("123456")
+InputFile::file_id("123456".into())
```

Or you could also:

```diff
-InputFile::file_id("123456")
+InputFile::file_id(FileId("123456".to_string()))
```

And borrowed id types will have to be cloned now:

```diff
-bot.answer_callback_query(&q.id).await?;
+bot.answer_callback_query(q.id.clone()).await?;
```

Also `refund_star_payment`, `SuccessfulPayment` and `StarTransaction` switched from `String` to `TelegramTransactionId` in `telegram_payment_charge_id`/`id`:

```diff
-bot.refund_star_payment(user_id, "txn").await?;
+bot.refund_star_payment(user_id, "txn".into()).await?;
```

dptree's handler signature has changed:

```diff
type UpdHandler = Handler<
    'static,
-    DependencyMap,
    core::result::Result<(), Box<dyn std::error::Error + Send + Sync + 'static>>,
    teloxide::dispatching::DpHandlerDescription,
>;
```

## 0.14.1 -> 0.15.0

### teloxide

The `DispatcherBuilder::stack_size` method is now a no-op; you can remove it from your code if you use it:

```diff
Dispatcher::builder(bot, handler)
    .dependencies(dptree::deps![/* ... */])
    .default_handler(|upd| async move {
        log::warn!("Unhandled update: {:?}", upd);
    })
    .error_handler(LoggingErrorHandler::with_custom_text(
        "An error has occurred in the dispatcher",
    ))
-    .stack_size(8 * 1024 * 1024)
+
    .enable_ctrlc_handler()
    .build()
    .dispatch()
    .await;
```

Some underlying errors in `RequestError` and `DownloadError` are now wrapped in an `Arc` (e.g., `reqwest::Error`, `serde_json::Error` and others). If you happen to construct those variants, you must now wrap them via `Arc::new`:

```diff
- RequestError::Network(my_error)
+ RequestError::Network(Arc::new(my_error))
```

(This is done in order to implement `Clone` for `RequestError` and `DownloadError`.)

Also, note that our examples now contain code with "middlewares" that show how to execute functions _before_ and _after_ some endpoint:
  - [`examples/middlewares.rs`]
  - [`examples/middlewares_fallible.rs`]

[`examples/middlewares.rs`]: crates/teloxide/examples/middlewares.rs
[`examples/middlewares_fallible.rs`]: crates/teloxide/examples/middlewares_fallible.rs

## 0.13 -> 0.14

### teloxide

We have finally introduced three different categories for syntactic sugar:

1. A new trait `RequestReplyExt` that adds `.reply_to(msg)`, equivalent to `.reply_parameters(ReplyParameters::new(msg.id))`

```diff
- bot.send_dice(msg.chat.id).reply_parameters(ReplyParameters::new(msg.id)).await?;
+ bot.send_dice(msg.chat.id).reply_to(msg).await?;
// or
+ bot.send_dice(msg.chat.id).reply_to(msg.id).await?;
```

2. A new trait `RequestLinkPreviewExt` that adds `.disable_link_preview(true)`, equivalent to `.link_preview_options(options)`

```diff
- let options = LinkPreviewOptions {
-     is_disabled: true,
-     url: None,
-     prefer_small_media: false,
-     prefer_large_media: false,
-     show_above_text: false,
- };
- bot.send_message(msg.chat.id, "https://github.com/teloxide/teloxide").link_preview_options(options).await?;
+ bot.send_message(msg.chat.id, "https://github.com/teloxide/teloxide").disable_link_preview(true).await?;
```

3. A new trait `BotMessagesExt` that adds a shorter method for anything that requires both `msg.id` and `msg.chat.id`:

```diff
- bot.edit_message_text(msg.chat.id, msg.id, text).await?;
+ bot.edit_text(msg, text).await?;
```

```diff
- bot.forward_message(to_chat_id, msg.chat.id, msg.id).await?;
+ bot.forward(to_chat_id, msg).await?;
```

```diff
- bot.delete_message(msg.chat.id, msg.id).await?;
+ bot.delete(msg).await?;
```

And others like `bot.edit_live_location`, `bot.stop_live_location`, `bot.set_reaction`, `bot.pin`, `bot.unpin`, `bot.edit_caption`, `bot.edit_media`, `bot.edit_reply_markup`, `bot.stop_poll_message` and `bot.copy` methods

#### Breaking changes introduced by newer TBA versions support

Type of argument `options` in `send_poll` method was changed from `Vec<String>` to `Vec<InputPollOption>`. But `InputPollOption` can be constructed from `String/&str`:

```diff
-let options: Vec<String> = vec!["First".to_owned(), "Second".to_owned(), "Third".to_owned()];
-bot.send_poll(msg.chat.id, "Question", options).await?;
+let options: Vec<InputPollOption> = vec!["First".into(), "Second".into(), "Third".into()];
+bot.send_poll(msg.chat.id, "Question", options).await?;
```

`getChat` method now returns `ChatFullInfo` struct instead of `Chat` and most of the fields and methods was moved from `Chat` to `ChatFullInfo`.
Also `available_reactions` was moved from `Chat` to `ChatPublicFullInfo`. `ChatFullInfo` got `available_reactions` method for convenience:

```diff
-let chat: Chat = bot.get_chat(msg.chat.id).await?;
-let availible_reactions = chat.available_reactions;
+let chat: ChatFullInfo = bot.get_chat(msg.chat.id).await?;
+let availible_reactions = chat.available_reactions();
```

`live_period` field type became `LivePeriod` everywhere instead of `u32` and it implements `Into<LivePeriod> for u32`:

```diff
-live_period: Some(1),
+live_period: Some(1.into()),
```

`mentioned_users()` method in the `ChatMemberUpdated` and `Message` structs no longer able to track mentioned users in the chat e.g. from pinned messages in it. `mentioned_users()` method in the `ChatJoinRequest` struct was removed completely as it become useless. The only way to track mentioned users again is to call `get_chat()` method and call `mentioned_users()` on the returned `ChatFullInfo` struct.

`provider_token` field in `InputMessageContentInvoice` struct and `sendInvoice` and `createInvoiceLink` methods is now optional:

```diff
bot.create_invoice_link(
    "Name",
    "Description",
    "payload",
-    "",
    "XTR",
    [LabeledPrice {
        label: "Subscription",
        amount: 100,
    }],
)
+.provider_token("provider_token")
.await?;
```

## 0.11 -> 0.12

### teloxide

The `rocksdb-storage` feature and associated items were removed. If you need to use RocksDB, you can use the [`teloxide-rocksdb`] crate.

[`teloxide-rocksdb`]: https://github.com/teloxide/teloxide-rocksdb

## 0.11 -> 0.11.3

### teloxide

We have introduced the new trait `CommandRepl` that replaces the old `commands_repl_(with_listener)` functions:

```diff
- teloxide::commands_repl(bot, answer, Command::ty())
+ Command::repl(bot, answer)
```

```diff
- teloxide::commands_repl_with_listener(bot, answer, listener, Command::ty())
+ Command::repl_with_listener(bot, answer, listener)
```

## 0.10 -> 0.11

### core

Requests can now be `.await`ed directly, without need of `.send()` or `AutoSend`.
If you previously used `AutoSend` adaptor, you can safely remove it:

```diff
-let bot = Bot::from_env().auto_send();
+let bot = Bot::from_env();
```

```diff
-async fn start(bot: AutoSend<Bot>, dialogue: MyDialogue, msg: Message) -> HandlerResult {
+async fn start(bot: Bot, dialogue: MyDialogue, msg: Message) -> HandlerResult {
```

`File`'s and `FileMeta`'s fields now don't have `file_` prefix.
If you previously accessed the fields, you'll need to change remove the prefix:

```diff
-_ = file.file_size;
+_ = file.size;
```

`Animation`, `Audio`, `Document`, `PassportFile`, `PhotoSize`, `Video`, `VideoNote` and `Voice` now contain `FileMeta` instead of its fields.
Together with rename of `FileMeta`'s fields, you'll need to change `_` to `.`:

```diff
-_ = animation.file_size;
+_ = animation.file.size;
```

Message id fields and parameters now use `MessageId` type, instead of `i32`.
You may need to change code accordingly:

```diff
-let id: i32 = message.id;
+let id: MessageId = message.id;
```
```diff
let (cid, mid): (ChatId, i32) = get_message_to_delete_from_db();
-bot.delete_message(cid, mid).await?;
+bot.delete_message(cid, MessageId(mid)).await?;
```

Note that at the same time `MessageId` is now a tuple struct.
If you've accessed its only field you'll need to change it too:

```diff
-let MessageId { message_id } = bot.copy_message(dst_chat, src_chat, mid).await?;
+let MessageId(message_id) = bot.copy_message(dst_chat, src_chat, mid).await?;
save_to_db(message_id);
```

Because of API updates `Sticker` type was refactored again.
You may need to change code accordingly.
See `Sticker` documentation for more information about the new structure.

### teloxide

You can now write `Ok(())` instead of `respond(())` at the end of closures provided to RELPs:

```diff
teloxide::repl(bot, |bot: Bot, msg: Message| async move {
    bot.send_dice(msg.chat.id).await?;
-    respond(())
+    Ok(())
})
.await;
```

This is because REPLs now require the closure to return `RequestError` instead of a generic error type, so type inference works perfectly for a return value. If you use something other than `RequestError`, you can transfer your code to `teloxide::dispatching`, which still permits a generic error type.

"Stop tokens" were refactored, the trait is now removed and the types were renamed:

```diff
-use teloxide::dispatching::stop_token::{AsyncStopToken, AsyncStopFlag};
+use teloxide::stop::{StopToken, StopFlag, mk_stop_token};

-let (token, flag): (AsyncStopToken, AsyncStopFlag) = AsyncStopToken::new_pair();
+let (token, flag): (StopToken, StopFlag) = mk_stop_token();
```

### macros

`parse_with` now accepts a Rust _path_ to a custom parser function instead of a string:

```diff
fn custom_parser(input: String) -> Result<(u8,), ParseError> {
    todo!()
}

#[derive(BotCommands)]
enum Command {
-    #[command(parse_with = "custom_parser")]
+    #[command(parse_with = custom_parser)]
    Num(u8),
}
```

`rename` now only renames a command literally; use `rename_rule` to change the case of a command:

```diff
#[derive(BotCommands)]
- #[command(rename = "lowercase", description = "These commands are supported:")]
+ #[command(rename_rule = "lowercase", description = "These commands are supported:")]
enum Command {
    // ...
}
```

## 0.9 -> 0.10

### core

We've added some convenience functions to `InlineKeyboardButton` so it's easier to construct it. Consider using them instead of variants:
```diff
-InlineKeyboardButton::new("text", InlineKeyboardButtonKind::Url(url))
+InlineKeyboardButton::url("text", url)
```

`file_size` fields are now `u32`, you may need to update your code accordingly:

```diff
-let file_size: u64 = audio.file_size?;
+let file_size: u32 = audio.file_size;
```

Some places now use `FileMeta` instead of `File`, you may need to change types.

`Sticker` and `StickerSet` now has a `kind` field instead of `is_animated` and `is_video`:

```diff
+use teloxide::types::StickerKind::*;
-match () {
+match sticker.kind {
-    _ if sticker.is_animated => /* handle animated */,
+    Animated => /* handle animated */,
-    _ if sticker.is_video => /* handle video */,
+    Video => /* handle video */,
-    _ => /* handle normal */,
+    Webp => /* handle normal */,
}
```

### teloxide

Teloxide itself doesn't have any major API changes.
Note however that some function were deprecated:
- Instead of `dispatching::update_listeners::polling` use `polling_builder`
- Instead of `Dispatcher::setup_ctrlc_handler` use `DispatcherBuilder::enable_ctrlc_handler`

## 0.7 -> 0.8

### core

`user.id` now uses `UserId` type, `ChatId` now represents only _chat id_, not channel username, all `chat_id` function parameters now accept `Recipient` (if they allow for channel usernames).

If you used to work with chat/user ids (for example saving them to a database), you may need to change your code to account for new types. Some examples how that may look like:
```diff
-let user_id: i64 = user.id;
+let UserId(user_id) = user.id;
db.save(user_id, ...);

-let chat_id: i64 = db.get();
+let chat_id = ChatId(db.get());
bot.send_message(chat_id, "Hi!").await?;
```

`RequestError::RetryAfter` now has a field of type `Duration`, instead of `i32`.

### teloxide

The old dispatching system was removed. If you still hasn't moved to the new one, read the [0.5 -> 0.6 migration guide] for more information on this topic. Note that since the old dispatching was removed, the new dispatching system now lives in the `dispatching` module, **not** `dispatching2` module.

If you implement `UpdateListener` yourself, note that `StopToken` is now required to be `Send`.

`BotCommand` trait was renamed to `BotCommands`. `BotCommands::descriptions` not returns `CommandDescriptions` instead of `String`. To get string, you can call `.to_string()`.

`#[derive(DialogueState)]` is deprecated in favour of `teloxide::handler!`, a more flexible API for dealing with dialogues. [`examples/dialogue.rs`](https://github.com/teloxide/teloxide/blob/03521bfd3d68f6f576dcc44b5473aaa5ce9b553f/examples/dialogue.rs) shows how to use it.

[0.5 -> 0.6 migration guide]: #05---06

## 0.6 -> 0.7

### teloxide

In order to make `Dispatcher` implement `Send`, `DispatcherBuilder::{default_handler, error_handler}` now accept handlers that implements `Send + Sync`. If you used `!Send` or `!Sync` handlers here, you may need to change that.

## 0.5 -> 0.6

### core

 - `InputFile` now can't be created like `InputFile::Url(url)` or matched on, use constructors like `InputFile::url`, `InputFile::file`, etc.
 - `RequestError` and `DownloadError` error variants were slightly renamed
- `ChatPermissions` is now bitflags.

### teloxide

v0.6 of teloxide introduces a new dispatching model based on the [chain of responsibility pattern]. To use it, you need to replace `prelude` with `prelude2` and `dispatching` with `dispatching2`. Instead of using old REPLs, you should now use `teloxide::repls2`.

The whole design is different from the previous one based on Tokio streams. In this section, we are only to address the most common usage scenarios.

First of all, now there are no streams. Instead of using streams, you use [`dptree`], which is a more suitable alternative for our purposes. Thus, if you previously used `Dispatcher::messages_handler`, now you should use `Update::filter_message()`, and so on.

Secondly, `Dispatcher` has been split into two separate abstractions: `DispatcherBuilder` and `Dispatcher`. The calling sequence is simple: you call `Dispatcher::builder(bot, handler)`, set up your stuff, and then call `.build()` to obtain `Dispatcher`. Later, you can `.setup_ctrlc_handler()` on it and finally `.dispatch()` (or `.dispatch_with_listener()`).

Lastly, the dialogue management system has been greatly simplified. Just compare the [new `examples/dialogue.rs`](https://github.com/teloxide/teloxide/blob/25f863402d4f377f573ce2ba394f5b768ee8052e/examples/dialogue.rs) with the [old one](https://github.com/teloxide/teloxide/tree/2a6067fe94773a0015627a6aaa1930b8f88b6da0/examples/dialogue_bot/src) to see the difference. Now you don't need `TransitionIn`, `TransitionOut`, `#[teloxide(subtransition)]`, etc. All you need is to derive `DialogueState` for your FSM enumeration, call `.enter_dialogue()` and write handlers for each of a dialogue's states. Instead of supplying dependencies in the `aux` parameter of `Transition::react`, you can just call `.dependencies()` while setting up the dispatcher and all the dependencies will be passed to your handler functions as parameters.

For more information, please look at the appropriate documentation pages and the [updated examples](https://github.com/teloxide/teloxide/tree/master/examples). Note that, in one of the upcoming releases, the old dispatching model will be removed, so we highly encourage you to migrate your bots to the new one.

Thanks for using teloxide!

[chain of responsibility pattern]: https://en.wikipedia.org/wiki/Chain-of-responsibility_pattern
[`dptree`]: https://github.com/p0lunin/dptree

## 0.4 -> 0.5

### core

#### Field type changes

Types of some fields were changed to be more accurate. 
If you used them, you may need to change types in your code too.

Example:
```diff
let ps: PhotoSize = /* ... */;
-let w: i32 = ps.width;
+let w: u32 = ps.width;
```

List of changed types:
- `PhotoSoze::width`: `i32` -> `u32`
- `PhotoSoze::height`: `i32` -> `u32`
- `Restricted::until_date`: `i32` -> `DateTime<Utc>`
- `Kicked::until_date` (`Banned::until_date`): `i32` -> `DateTime<Utc>`
- `PublicChatSupergroup::slow_mode_delay`: `Option<i32>` -> `Option<u32>`
- `User::id`: `i32` -> `i64` (note: all methods which are accepting `user_id` were changed too)


#### Method output types

In teloxide `v0.4` (core `v0.2`) some API methods had wrong return types.
This made them practically unusable as they've always returned parsing error.
On the off-chance you were using the methods, you may need to adjust types in your code.

List of changed return types:
- `get_chat_administrators`: `ChatMember` -> `Vec<ChatMember>`
- `send_chat_action`: `Message` -> `True`
- `leave_chat`: `String` -> `True`
- `pin_chat_message`: `String` -> `True`
- `set_chat_description`: `String` -> `True`
- `set_chat_photo`: `String` -> `True`
- `set_chat_title`: `String` -> `True`
- `unpin_all_chat_messages`: `String` -> `True`
- `unpin_chat_message`: `String` -> `True`


#### Method parameter types

Some API methods accept different types now. 
If you've used changed parameters, you need to adjust code for new types.

Examples:
```diff
let bot = Bot::new("TOKEN").auto_send();

-bot.set_webhook("url").await?;
+bot.set_webhook(Url::parse("url").unwrap()).await?;

let link = bot
    .create_chat_invite_link(chat_id)
-    .expire_date(timestamp)
# Note: this is not the only way to create `DateTime`. Refer to `chrono` docs for more.
+    .expire_date(DateTime::<Utc>::from_utc(
+        NaiveDateTime::from_timestamp(timestamp, 0), Utc)
+    )
    .await?;
```

See also: [teloxide examples fixes](https://github.com/teloxide/teloxide/pull/408/files/369e43aa7ed1b192d326e6bdfe76f3560001353f..18f88cc034e97fd437c48930728c1d5d2da7a14d).

List of changed required params:
- `SetWebhook::url`: `String` -> `Url`

List of changed optional params:
- `AnswerCallbackQuery::url`: `String` -> `Url`
- `SendInvoice::photo_url`: `String` -> `Url`
- `CreateChatInviteLink::expire_date`: `i64` -> `DateTime<Utc>` 
- `EditChatInviteLink::expire_date`: `i64` -> `DateTime<Utc>` 
- `KickChatMember::until_date`: `u64` -> `DateTime<Utc>` 
- `RestrictChatMember::until_date`: `u64` -> `DateTime<Utc>` 
- `SendPoll::close_date`: `u64` -> `DateTime<Utc>` 


#### Renamed items

Some items (fields, variants, types, methods) were renamed.
If you used them, you should start using new names.

Example:
```diff
-bot.send_chat_action(chat, ChatAction::RecordAudio).await?;
+bot.send_chat_action(chat, ChatAction::RecordVoice).await?;

-if chat_member.is_kicked() {
+if chat_member.is_banned() {
    /* ... */
}
```

List of renamed items:
- `ChatAction::RecordAudio` -> `RecordVoice`
- `ChatAction::UploadAudio` -> `UploadVoice`
- `ChatMemberKind::Creator` -> `Owner`
- `ChatMemberKind::Kicked` -> `Banned`
- `Creator` -> `Owner`
- `Kicked` -> `Banned`
- `ChatMemberKind::is_Creator` -> `is_owner` *
- `ChatMemberKind::is_kicked` -> `is_banned` *
- `ChatMemberStatus::Creator` -> `Owner`
- `ChatMemberStatus::Kicked` -> `Banned`
- `kick_chat_member` -> `ban_chat_member` *
- `get_chat_members_count` -> `get_chat_member_count` *

\* Old methods are still accessible, but deprecated


#### Added `impl Clone` for {`CacheMe`, `DefaultParseMode`, `Throttle`}

Previously said bot adaptors were lacking `Clone` implementation. 
To work around this issue it was proposed to wrap bot in `Arc`.
Now it's not required, so you can remove the `Arc`:

```diff
let bot = Bot::new(token).parse_mode(ParseMode::MarkdownV2);
-let bot = Arc::new(bot);
```


### teloxide

#### Mutable reference for dispatching

`Dispatcher::dispatch` and `Dispatcher::dispatch_with_listener` now require mutable (unique) reference to self.
If you've used variable to store `Dispatcher`, you need to make it mutable:

```diff
-let dp = Dispatcher::new();
+let mut dp = Dispatcher::new();
/* ... */
dp.dispatch();
```


#### Listener refactor

`UpdateListener` trait was refactored.
If you've used `polling`/`polling_default` provided by teloxide, no changes are required.
If, however, you've used or implemented `UpdateListener` directly or used a `Stream` as a listener, 
then you need to refactor your code too.

See also: [teloxide examples fixes](https://github.com/teloxide/teloxide/pull/385/files/8785b8263cb4caebf212e2a66a19f73e653eb060..c378d6ef4e524da96718beec6f989e8ac51d1531).


#### `polling_default`

`polling_default` is now async, but removes webhook.

Example fix:
```diff
-let listener = polling_default(bot);
+let listener = polling_default(bot).await;
```
