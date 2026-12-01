//!
use std::{net::SocketAddr, num::NonZeroUsize};

#[cfg(feature = "webhooks-axum")]
use crate::requests::Requester;
use crate::types::{AllowedUpdate, InputFile};

/// Options related to setting up webhooks.
#[must_use]
pub struct Options {
    /// Local address to listen to.
    pub address: SocketAddr,

    /// Public url that Telegram will send updates to.
    ///
    /// Note:
    /// - At the time of writing only ports 443, 80, 88 and 8443 [are
    ///   supported][set_webhook]
    /// - This url must be forwarded to the [address][addr] in order for webhook
    ///   to work
    /// - This url should be kept private, otherwise malicious actors can
    ///   pretend to be Telegram and send fake updates to your bot
    ///
    /// [set_webhook]: https://core.telegram.org/bots/api#setwebhook
    /// [addr]: (self::Options.address)
    pub url: url::Url,

    /// Server-internal path to listen for requests on.
    ///
    /// This can differ from the path in `url` when you use a reverse proxy.
    ///
    /// Default - the URL path is reused.
    pub path: String,

    /// Upload your public key certificate so that the root certificate in use
    /// can be checked. See Telegram's [self-signed guide] for details.
    ///
    /// [self-signed guide]: https://core.telegram.org/bots/self-signed
    ///
    /// Default - None.
    pub certificate: Option<InputFile>,

    /// Maximum allowed number of simultaneous HTTPS connections to the webhook
    /// for update delivery, 1-100. Defaults to 40. Use lower values to limit
    /// the load on your bot's server, and higher values to increase your bot's
    /// throughput.
    ///
    /// Default - None.
    pub max_connections: Option<u8>,

    /// Pass `true` to drop all pending updates.
    ///
    /// Default - false.
    pub drop_pending_updates: bool,

    /// A secret token to be sent in a header “X-Telegram-Bot-Api-Secret-Token”
    /// in every webhook request, 1-256 characters. Only characters `A-Z`,
    /// `a-z`, `0-9`, `_` and `-` are allowed. The header is useful to ensure
    /// that the request comes from a webhook set by you.
    ///
    /// `teloxide` generates a random token when setting up the webhook if no
    /// token was provided. With manual setup, supply the same token used when
    /// registering the webhook with Telegram.
    pub secret_token: Option<String>,

    /// Update types to request from Telegram when registering the webhook.
    /// If `None`, Telegram retains its previous setting.
    pub allowed_updates: Option<Vec<AllowedUpdate>>,

    /// The number of updates that can wait in the listener's queue. The
    /// webhook replies with HTTP 503 when the queue is full, so Telegram can
    /// retry delivery. Defaults to 128. Must not exceed Tokio's semaphore
    /// permit limit.
    pub queue_capacity: NonZeroUsize,

    #[cfg(feature = "webhooks-axum")]
    check_secret_token: bool,
}

impl Options {
    /// Construct a new webhook options, see [`Options::address`] and
    /// [`Options::url`] for details.
    pub fn new(address: SocketAddr, url: url::Url) -> Self {
        let path = url.path().to_owned();
        Self {
            address,
            url,
            path,
            certificate: None,
            max_connections: None,
            drop_pending_updates: false,
            secret_token: None,
            allowed_updates: None,
            queue_capacity: NonZeroUsize::new(128).unwrap(),
            #[cfg(feature = "webhooks-axum")]
            check_secret_token: true,
        }
    }

    /// Specify a custom routing path. This can be useful when the server is
    /// behind a reverse proxy. By default, the path will be taken from the
    /// public URL.
    pub fn path(self, path: String) -> Self {
        Self { path, ..self }
    }

    /// Upload your public key certificate so that the root certificate in use
    /// can be checked. See Telegram's [self-signed guide] for details.
    ///
    /// [self-signed guide]: https://core.telegram.org/bots/self-signed
    pub fn certificate(self, v: InputFile) -> Self {
        Self { certificate: Some(v), ..self }
    }

    /// Maximum allowed number of simultaneous HTTPS connections to the webhook
    /// for update delivery, 1-100. Defaults to 40. Use lower values to limit
    /// the load on your bot's server, and higher values to increase your bot's
    /// throughput.
    pub fn max_connections(self, v: u8) -> Self {
        Self { max_connections: Some(v), ..self }
    }

    /// Drop all pending updates before setting up webhook.
    pub fn drop_pending_updates(self) -> Self {
        Self { drop_pending_updates: true, ..self }
    }

    /// A secret token to be sent in a header “X-Telegram-Bot-Api-Secret-Token”
    /// in every webhook request, 1-256 characters. Only characters `A-Z`,
    /// `a-z`, `0-9`, `_` and `-` are allowed. The header is useful to ensure
    /// that the request comes from a webhook set by you.
    ///
    /// ## Panics
    ///
    /// If the token is invalid.
    #[track_caller]
    pub fn secret_token(mut self, token: String) -> Self {
        check_secret(token.as_bytes()).expect("Invalid secret token");

        #[cfg(feature = "webhooks-axum")]
        {
            self.check_secret_token = true;
        }
        self.secret_token = Some(token);
        self
    }

    /// Disable secret token verification. Use this only if the webhook is
    /// authenticated before requests reach the router (e.g. by a reverse
    /// proxy). When teloxide registers the webhook, it omits the secret
    /// token.
    #[cfg(feature = "webhooks-axum")]
    pub fn without_secret_token_check(self) -> Self {
        Self { check_secret_token: false, secret_token: None, ..self }
    }

    /// Set which update types Telegram should send. Without this option,
    /// Telegram may still deliver all types: dispatcher hints only filter
    /// new requests locally and do not change Telegram's previous setting.
    ///
    /// An explicit list takes precedence over dispatcher hints. An empty list
    /// requests Telegram's default update types and disables local filtering.
    /// For manual webhook registration, set `allowed_updates` in the Telegram
    /// request yourself; these options can only filter locally in that case.
    pub fn allowed_updates(self, allowed_updates: Vec<AllowedUpdate>) -> Self {
        Self { allowed_updates: Some(allowed_updates), ..self }
    }

    /// Set the maximum number of updates waiting in the listener's queue.
    ///
    /// ## Panics
    ///
    /// With `webhooks-axum`, if the capacity is above Tokio's semaphore permit
    /// limit.
    #[track_caller]
    pub fn queue_capacity(self, queue_capacity: NonZeroUsize) -> Self {
        #[cfg(feature = "webhooks-axum")]
        assert!(queue_capacity.get() <= tokio::sync::Semaphore::MAX_PERMITS);
        Self { queue_capacity, ..self }
    }

    /// Returns `self.secret_token`, generating a new one if it's `None`.
    ///
    /// After a call to this function `self.secret_token` is always `Some(_)`.
    ///
    /// **Note**: if you leave webhook setup to teloxide, it will automatically
    /// generate a secret token. Call this function only if you need to know the
    /// secret (for example because you are calling `set_webhook` by yourself).
    pub fn get_or_gen_secret_token(&mut self) -> &str {
        self.secret_token.get_or_insert_with(gen_secret_token)
    }
}

#[cfg(feature = "webhooks-axum")]
pub use self::axum::{axum, axum_no_setup, axum_to_router, AxumWebhookError};

#[cfg(feature = "webhooks-axum")]
mod axum;

// TODO: add different implementation (for example: warp)

/// Calls `set_webhook` with arguments from `options`.
///
/// Note: this takes out `certificate`.
#[cfg(feature = "webhooks-axum")]
async fn setup_webhook<R>(bot: R, options: &mut Options) -> Result<(), R::Err>
where
    R: Requester,
{
    use crate::requests::Request;
    use teloxide_core::requests::HasPayload;

    let &mut Options {
        ref url,
        ref mut certificate,
        max_connections,
        drop_pending_updates,
        ref allowed_updates,
        check_secret_token,
        ref secret_token,
        ..
    } = options;

    let mut req = bot.set_webhook(url.clone());
    req.payload_mut().certificate = certificate.take();
    req.payload_mut().max_connections = max_connections;
    req.payload_mut().drop_pending_updates = Some(drop_pending_updates);
    if check_secret_token {
        req.payload_mut().secret_token.clone_from(secret_token);
    }
    req.payload_mut().allowed_updates.clone_from(allowed_updates);

    req.send().await?;

    Ok(())
}

/// Generates a random string consisting of 32 characters (`a-z`, `A-Z`, `0-9`,
/// `_` and `-`).
fn gen_secret_token() -> String {
    use rand::{distr::Uniform, Rng};
    const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-";
    const SECRET_LENGTH: usize = 32;

    let random = rand::rng()
        .sample_iter(Uniform::new(0, CHARSET.len()).unwrap())
        .map(|idx| CHARSET[idx] as char)
        .take(SECRET_LENGTH);

    let mut secret = String::with_capacity(SECRET_LENGTH);
    secret.extend(random);

    secret
}

fn check_secret(bytes: &[u8]) -> Result<&[u8], &'static str> {
    let len = bytes.len();

    if !(1..=256).contains(&len) {
        return Err("secret token length must be in range 1..=256");
    }

    let is_not_supported =
        |c: &_| !matches!(c, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'-');
    if bytes.iter().any(is_not_supported) {
        return Err("secret token must only contain of `a-z`, `A-Z`, `0-9`, `_` and `-` characters");
    }

    Ok(bytes)
}
