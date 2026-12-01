use std::{
    convert::Infallible,
    future::Future,
    io,
    pin::Pin,
    sync::{Arc, RwLock},
    task::{Context, Poll},
};

use axum::{
    extract::{FromRequestParts, State},
    http::{request::Parts, status::StatusCode},
};
use futures::{future::Shared, FutureExt, Stream};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;

use crate::{
    requests::Requester,
    stop::{mk_stop_token, StopFlag, StopToken},
    types::{AllowedUpdate, Update, UpdateKind},
    update_listeners::{webhooks::Options, AsUpdateStream, UpdateListener},
};

/// An error starting an Axum webhook server.
#[derive(Debug, thiserror::Error)]
pub enum AxumWebhookError<E> {
    /// The local socket could not be bound.
    #[error("could not bind the webhook server: {0}")]
    Bind(#[from] io::Error),
    /// Telegram rejected or could not be reached for webhook setup.
    #[error("could not register the webhook: {0}")]
    SetWebhook(#[source] E),
}

/// Webhook implementation based on the [mod@axum] framework.
///
/// This function does all the work necessary for webhook to work, it:
/// - Binds the local socket, then calls [`set_webhook`] so Telegram starts
///   sending updates our way
/// - Spawns [mod@axum] server listening for updates
/// - When the update listener is [`stop`]ped, calls [`delete_webhook`]
///
/// [`set_webhook`]: crate::payloads::SetWebhook
/// [`delete_webhook`]: crate::payloads::DeleteWebhook
/// [`stop`]: crate::stop::StopToken::stop
///
/// ## Panics
///
/// If the webhook options are invalid (see [`axum_no_setup`]).
///
/// ## Fails
///
/// If the socket cannot be bound or `set_webhook()` fails.
///
/// ## See also
///
/// [`axum_to_router`] and [`axum_no_setup`] for lower-level versions of this
/// function.
pub async fn axum<R>(
    bot: R,
    options: Options,
) -> Result<impl UpdateListener<Err = Infallible>, AxumWebhookError<R::Err>>
where
    R: Requester + Send + 'static,
    <R as Requester>::DeleteWebhook: Send,
{
    let tcp_listener = tokio::net::TcpListener::bind(options.address).await?;

    let (mut update_listener, stop_flag, app) =
        axum_to_router(bot, options).await.map_err(AxumWebhookError::SetWebhook)?;
    let stop_token = update_listener.stop_token();

    tokio::spawn(async move {
        if let Err(err) = axum::serve(tcp_listener, app).with_graceful_shutdown(stop_flag).await {
            stop_token.stop();
            log::error!("Axum webhook server error: {err}");
        }
    });

    Ok(update_listener)
}

/// Webhook implementation based on the [mod@axum] framework that can reuse
/// existing [mod@axum] server.
///
/// This function does most of the work necessary for webhook to work, it:
/// - Calls [`set_webhook`], so telegram starts sending updates our way
/// - When the update listener is [`stop`]ped, calls [`delete_webhook`]
///
/// The only missing part is running [mod@axum] server with a returned
/// [`axum::Router`].
///
/// This function is intended to be used in cases when you already have an
/// [mod@axum] server running and can reuse it for webhooks.
///
/// **Note**: in order for webhooks to work, you need to use returned
/// [`axum::Router`] in an [mod@axum] server that is bound to
/// [`options.address`].
///
/// It may also be desired to use [`with_graceful_shutdown`] with the returned
/// future in order to shutdown the server with the [`stop`] of the listener.
///
/// Set [`Options::allowed_updates`] to select which updates Telegram sends.
/// Without it, dispatcher hints only filter webhook updates locally and do
/// not change which updates Telegram sends.
///
/// [`set_webhook`]: crate::payloads::SetWebhook
/// [`delete_webhook`]: crate::payloads::DeleteWebhook
/// [`stop`]: crate::stop::StopToken::stop
/// [`options.address`]: Options::address
/// [`with_graceful_shutdown`]: axum::serve::Serve::with_graceful_shutdown
///
/// ## Returns
///
/// An update listener, stop future, and Axum router on success.
///
/// The "stop-future" is resolved after [`stop`] is called on the stop token of
/// the returned update listener, and it attempts to delete the webhook. Poll
/// it even if your shared server will continue running, to perform that
/// cleanup.
///
/// ## Panics
///
/// If the webhook options are invalid (see [`axum_no_setup`]).
///
/// ## Fails
///
/// If `set_webhook()` fails.
///
/// ## See also
///
/// [`fn@axum`] for higher-level and [`axum_no_setup`] for lower-level
/// versions of this function.
pub async fn axum_to_router<R>(
    bot: R,
    mut options: Options,
) -> Result<
    (impl UpdateListener<Err = Infallible>, impl Future<Output = ()> + Send, axum::Router),
    R::Err,
>
where
    R: Requester + Send,
    <R as Requester>::DeleteWebhook: Send,
{
    use crate::{requests::Request, update_listeners::webhooks::setup_webhook};
    if options.check_secret_token {
        options.get_or_gen_secret_token();
    }
    let (listener, stop_flag, router) = build_router(&options);
    setup_webhook(&bot, &mut options).await?;

    let stop_flag = stop_flag.then(move |()| async move {
        // This assignment is needed to not require `R: Sync` since without it `&bot`
        // temporary lives across `.await` points.
        let req = bot.delete_webhook().send();
        let res = req.await;
        if let Err(err) = res {
            log::error!("Couldn't delete webhook: {err}");
        }
    });

    Ok((listener, stop_flag, router))
}

/// Webhook implementation based on the [mod@axum] framework that doesn't
/// perform any Telegram API calls.
///
/// Set [`Options::secret_token`] to the secret used to register the webhook,
/// or explicitly use [`Options::without_secret_token_check`] if a trusted
/// upstream service authenticates requests.
///
/// Dispatcher hints filter locally unless [`Options::allowed_updates`] is
/// explicitly set. Telegram may still deliver all update types; its delivery
/// settings are controlled separately when registering the webhook.
///
/// ## Note about the stop-future
///
/// This function returns a future that is resolved when `.stop()` is called on
/// a stop token of the update listener. Note that even if the future is not
/// used, after `.stop()` is called, the listener closes its queue, drains
/// already accepted updates, and ends without waiting for another request.
///
/// ## Panics
///
/// If secret token verification is enabled but the token is missing or invalid,
/// or if the queue capacity or route path is invalid.
///
/// ## See also
///
/// [`fn@axum`] and [`axum_to_router`] for higher-level versions of this
/// function.
pub fn axum_no_setup(
    options: Options,
) -> (impl UpdateListener<Err = Infallible>, impl Future<Output = ()>, axum::Router) {
    build_router(&options)
}

fn build_router(options: &Options) -> (WebhookListener, Shared<StopFlag>, axum::Router) {
    use axum::routing::post;
    use tower_http::trace::TraceLayer;

    let secret = options.check_secret_token.then(|| {
        let token = options.secret_token.as_deref().expect(
            "axum_no_setup requires a secret token or Options::without_secret_token_check()",
        );
        super::check_secret(token.as_bytes()).expect("Invalid secret token");
        Arc::from(token.as_bytes())
    });
    let (tx, rx) = mpsc::channel(options.queue_capacity.get());

    let (stop_token, stop_flag) = mk_stop_token();
    // A StopFlag can have a single underlying waker. Share the future to wake
    // both the receiver and the optional Axum server/cleanup future.
    let stop = stop_flag.clone().shared();
    let filter = Arc::new(RwLock::new(options.allowed_updates.clone()));

    let app = axum::Router::new()
        .route(&options.path, post(telegram_request))
        .layer(TraceLayer::new_for_http())
        .with_state(WebhookState { tx, flag: stop_flag, secret, filter: Arc::clone(&filter) });

    let listener = WebhookListener {
        stop_token,
        stream: WebhookStream { rx: ReceiverStream::new(rx), stop: stop.clone(), closed: false },
        filter,
        use_dispatcher_hint: options.allowed_updates.is_none(),
    };

    (listener, stop, app)
}

type AllowedFilter = Arc<RwLock<Option<Vec<AllowedUpdate>>>>;

#[derive(Clone)]
struct WebhookState {
    tx: mpsc::Sender<Result<Update, Infallible>>,
    flag: StopFlag,
    secret: Option<Arc<[u8]>>,
    filter: AllowedFilter,
}

struct WebhookListener {
    stop_token: StopToken,
    stream: WebhookStream,
    filter: AllowedFilter,
    use_dispatcher_hint: bool,
}

impl UpdateListener for WebhookListener {
    type Err = Infallible;

    fn stop_token(&mut self) -> StopToken {
        self.stop_token.clone()
    }

    fn hint_allowed_updates(&mut self, hint: &mut dyn Iterator<Item = AllowedUpdate>) {
        if self.use_dispatcher_hint {
            let allowed_updates = hint.collect();
            *self.filter.write().unwrap() = Some(allowed_updates);
        }
    }
}

impl<'a> AsUpdateStream<'a> for WebhookListener {
    type StreamErr = Infallible;
    type Stream = &'a mut WebhookStream;

    fn as_stream(&'a mut self) -> Self::Stream {
        &mut self.stream
    }
}

struct WebhookStream {
    rx: ReceiverStream<Result<Update, Infallible>>,
    stop: Shared<StopFlag>,
    closed: bool,
}

impl Stream for WebhookStream {
    type Item = Result<Update, Infallible>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if !self.closed && Pin::new(&mut self.stop).poll(cx).is_ready() {
            self.rx.close();
            self.closed = true;
        }
        Pin::new(&mut self.rx).poll_next(cx)
    }
}

async fn telegram_request(
    _: AuthenticateTelegramRequest,
    State(WebhookState { flag, tx, filter, .. }): State<WebhookState>,
    input: String,
) -> StatusCode {
    if flag.is_stopped() || tx.is_closed() {
        return StatusCode::SERVICE_UNAVAILABLE;
    }

    match serde_json::from_str::<Update>(&input) {
        Ok(mut update) => {
            // See HACK comment in
            // `teloxide_core::net::request::process_response::{closure#0}`
            if let UpdateKind::Error(value) = &mut update.kind {
                *value = serde_json::from_str(&input).unwrap_or_default();
            }

            if let Some(kind) = allowed_update_kind(&update.kind) {
                let filter = filter.read().unwrap();
                if filter
                    .as_ref()
                    .is_some_and(|allowed| !allowed.is_empty() && !allowed.contains(&kind))
                {
                    log::debug!("Dropping webhook update {:?} locally (type {kind:?})", update.id);
                    return StatusCode::OK;
                }
            }

            if flag.is_stopped() || tx.try_send(Ok(update)).is_err() {
                return StatusCode::SERVICE_UNAVAILABLE;
            }
        }
        Err(error) => {
            log::error!(
                "Cannot parse an update.\nError: {error:?}\nValue: {input}\n\
                 This is a bug in teloxide-core, please open an issue here: \
                 https://github.com/teloxide/teloxide/issues."
            );
        }
    };

    StatusCode::OK
}

struct AuthenticateTelegramRequest;

impl FromRequestParts<WebhookState> for AuthenticateTelegramRequest {
    type Rejection = StatusCode;

    fn from_request_parts(
        req: &mut Parts,
        state: &WebhookState,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let res = match &state.secret {
            None => Ok(Self),
            Some(secret) => {
                // FIXME: use a constant-time comparison here.
                let mut headers = req.headers.get_all("x-telegram-bot-api-secret-token").iter();
                match (headers.next(), headers.next()) {
                    (Some(header), None) => {
                        let provided = super::check_secret(header.as_bytes())
                            .map_err(|_| StatusCode::BAD_REQUEST);
                        match provided {
                            Ok(provided) if provided == secret.as_ref() => Ok(Self),
                            Ok(_) => Err(StatusCode::UNAUTHORIZED),
                            Err(err) => Err(err),
                        }
                    }
                    _ => Err(StatusCode::UNAUTHORIZED),
                }
            }
        };
        async { res }
    }
}

fn allowed_update_kind(kind: &UpdateKind) -> Option<AllowedUpdate> {
    use UpdateKind::*;
    Some(match kind {
        Message(_) => AllowedUpdate::Message,
        GuestMessage(_) => AllowedUpdate::GuestMessage,
        EditedMessage(_) => AllowedUpdate::EditedMessage,
        ChannelPost(_) => AllowedUpdate::ChannelPost,
        EditedChannelPost(_) => AllowedUpdate::EditedChannelPost,
        BusinessConnection(_) => AllowedUpdate::BusinessConnection,
        BusinessMessage(_) => AllowedUpdate::BusinessMessage,
        EditedBusinessMessage(_) => AllowedUpdate::EditedBusinessMessage,
        DeletedBusinessMessages(_) => AllowedUpdate::DeletedBusinessMessages,
        MessageReaction(_) => AllowedUpdate::MessageReaction,
        MessageReactionCount(_) => AllowedUpdate::MessageReactionCount,
        InlineQuery(_) => AllowedUpdate::InlineQuery,
        ChosenInlineResult(_) => AllowedUpdate::ChosenInlineResult,
        CallbackQuery(_) => AllowedUpdate::CallbackQuery,
        ShippingQuery(_) => AllowedUpdate::ShippingQuery,
        PreCheckoutQuery(_) => AllowedUpdate::PreCheckoutQuery,
        PurchasedPaidMedia(_) => AllowedUpdate::PurchasedPaidMedia,
        Poll(_) => AllowedUpdate::Poll,
        PollAnswer(_) => AllowedUpdate::PollAnswer,
        MyChatMember(_) => AllowedUpdate::MyChatMember,
        ChatMember(_) => AllowedUpdate::ChatMember,
        ChatJoinRequest(_) => AllowedUpdate::ChatJoinRequest,
        ChatBoost(_) => AllowedUpdate::ChatBoost,
        RemovedChatBoost(_) => AllowedUpdate::RemovedChatBoost,
        ManagedBot(_) => AllowedUpdate::ManagedBot,
        StoppedMessageGeneration(_) => AllowedUpdate::StoppedMessageGeneration,
        WidgetQuery(_) => AllowedUpdate::WidgetQuery,
        SharedWidgetQuery(_) => AllowedUpdate::SharedWidgetQuery,
        // Keep types that cannot be represented in AllowedUpdate, including
        // unknown or malformed types passed through the listener as Error.
        Subscription(_) | Error(_) => return None,
    })
}

#[cfg(test)]
mod tests {
    use std::{num::NonZeroUsize, time::Duration};

    use axum::{body::Body, http::Request, routing::post, Router};
    use futures::{poll, StreamExt};
    use tokio::{net::TcpListener, time::timeout};
    use tower::Service;

    use super::*;
    use crate::{types::UpdateId, Bot};

    const SECRET_HEADER: &str = "x-telegram-bot-api-secret-token";
    const SECRET: &str = "our-secret";
    const ADDRESS: &str = "127.0.0.1:0";
    const WAIT: Duration = Duration::from_secs(5);

    fn options() -> Options {
        Options::new(ADDRESS.parse().unwrap(), "https://example.test/webhook".parse().unwrap())
    }

    async fn deliver(router: &mut Router, token: Option<&str>, update_id: u32) -> StatusCode {
        let request = Request::post("/webhook");
        let request = match token {
            Some(token) => request.header(SECRET_HEADER, token),
            None => request,
        };
        let body = format!(
            r#"{{"update_id":{update_id},"message":{{"message_id":1,"date":0,"chat":{{"id":1,"type":"private"}},"text":"hi"}}}}"#,
        );
        router.call(request.body(Body::from(body)).unwrap()).await.unwrap().status()
    }

    #[test]
    #[should_panic(expected = "axum_no_setup requires a secret token")]
    fn webhook_no_setup_requires_secret_or_explicit_opt_out() {
        let _ = axum_no_setup(options());
    }

    #[tokio::test]
    async fn webhook_no_setup_checks_secret_unless_opted_out() {
        let (_listener, _stop, mut app) = axum_no_setup(options().secret_token(SECRET.to_owned()));
        assert_eq!(deliver(&mut app, None, 1).await, StatusCode::UNAUTHORIZED);
        assert_eq!(deliver(&mut app, Some("wrong-token"), 1).await, StatusCode::UNAUTHORIZED);
        assert_eq!(deliver(&mut app, Some("invalid secret"), 1).await, StatusCode::BAD_REQUEST);
        assert_eq!(deliver(&mut app, Some(SECRET), 1).await, StatusCode::OK);

        let (_listener, _stop, mut app) = axum_no_setup(options().without_secret_token_check());
        assert_eq!(deliver(&mut app, None, 1).await, StatusCode::OK);
        assert_eq!(deliver(&mut app, Some("ignore this header"), 2).await, StatusCode::OK);
    }

    #[tokio::test]
    async fn webhook_shutdown_wakes_idle_listener_and_stop_future() {
        let (mut listener, stop, mut app) = axum_no_setup(options().without_secret_token_check());
        let token = listener.stop_token();
        let (waiting, listener_is_waiting) = tokio::sync::oneshot::channel();
        let listener = tokio::spawn(async move {
            let stream = listener.as_stream();
            tokio::pin!(stream);
            assert!(poll!(stream.next()).is_pending());
            waiting.send(()).unwrap();
            assert!(stream.next().await.is_none());
        });

        tokio::pin!(stop);
        assert!(poll!(&mut stop).is_pending());
        timeout(WAIT, listener_is_waiting).await.unwrap().unwrap();
        token.stop();
        timeout(WAIT, async {
            stop.await;
            listener.await.unwrap();
        })
        .await
        .unwrap();
        assert_eq!(deliver(&mut app, None, 1).await, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn webhook_returns_503_when_full_and_accepts_retries_after_drain() {
        let (mut listener, _stop, mut app) = axum_no_setup(
            options().without_secret_token_check().queue_capacity(NonZeroUsize::new(1).unwrap()),
        );
        assert_eq!(deliver(&mut app, None, 1).await, StatusCode::OK);
        assert_eq!(deliver(&mut app, None, 2).await, StatusCode::SERVICE_UNAVAILABLE);

        let stream = listener.as_stream();
        tokio::pin!(stream);
        assert_eq!(timeout(WAIT, stream.next()).await.unwrap().unwrap().unwrap().id, UpdateId(1));
        assert_eq!(deliver(&mut app, None, 2).await, StatusCode::OK);
        assert_eq!(timeout(WAIT, stream.next()).await.unwrap().unwrap().unwrap().id, UpdateId(2));
        assert!(poll!(stream.next()).is_pending());
    }

    #[tokio::test]
    async fn webhook_honors_dispatcher_hint_without_overriding_explicit_options() {
        for (options, expect_message) in [
            (options(), false),
            (options().allowed_updates(vec![AllowedUpdate::Message]), true),
            (options().allowed_updates(vec![]), true),
        ] {
            let (mut listener, _stop, mut app) =
                axum_no_setup(options.without_secret_token_check());
            listener.hint_allowed_updates(&mut [AllowedUpdate::CallbackQuery].into_iter());
            assert_eq!(deliver(&mut app, None, 1).await, StatusCode::OK);

            let stream = listener.as_stream();
            tokio::pin!(stream);
            match poll!(stream.next()) {
                Poll::Ready(Some(Ok(update))) if expect_message => {
                    assert!(matches!(update.kind, UpdateKind::Message(_)));
                }
                Poll::Pending if !expect_message => {}
                other => panic!("unexpected stream result: {other:?}"),
            }
        }
    }

    #[tokio::test]
    async fn webhook_reports_bind_failure_without_calling_telegram() {
        let occupied = TcpListener::bind(ADDRESS).await.unwrap();
        let api = TcpListener::bind(ADDRESS).await.unwrap();
        let bot = Bot::new("TOKEN")
            .set_api_url(format!("http://{}", api.local_addr().unwrap()).parse().unwrap());
        let options = Options { address: occupied.local_addr().unwrap(), ..options() };
        let error = timeout(WAIT, axum(bot, options)).await.unwrap().err().unwrap();
        assert!(
            matches!(error, AxumWebhookError::Bind(err) if err.kind() == io::ErrorKind::AddrInUse)
        );
        assert!(poll!(std::pin::pin!(api.accept())).is_pending());
    }

    #[tokio::test]
    async fn webhook_registration_sends_allowed_updates_and_matching_generated_secret() {
        let (tx, mut rx) = mpsc::channel(1);
        let api = Router::new().route(
            "/botTOKEN/SetWebhook",
            post(move |input: String| async move {
                tx.try_send(input).unwrap();
                r#"{"ok":true,"result":true}"#
            }),
        );
        let socket = TcpListener::bind(ADDRESS).await.unwrap();
        let bot = Bot::new("TOKEN")
            .set_api_url(format!("http://{}", socket.local_addr().unwrap()).parse().unwrap());
        let server = tokio::spawn(async move { axum::serve(socket, api).await });

        let (_listener, _stop, mut app) = timeout(
            WAIT,
            axum_to_router(bot, options().allowed_updates(vec![AllowedUpdate::Message])),
        )
        .await
        .unwrap()
        .unwrap();
        let request = rx.try_recv().unwrap();
        assert!(request.contains("name=\"allowed_updates\"\r\n\r\n[\"message\"]\r\n"));
        let (_, secret) = request.split_once("name=\"secret_token\"\r\n\r\n").unwrap();
        let (secret, _) = secret.split_once("\r\n").unwrap();
        assert_eq!(deliver(&mut app, None, 1).await, StatusCode::UNAUTHORIZED);
        assert_eq!(deliver(&mut app, Some(secret), 1).await, StatusCode::OK);
        server.abort();
    }
}
