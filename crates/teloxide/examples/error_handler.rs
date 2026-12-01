use std::sync::Arc;

use teloxide::{error_handlers::OnError, prelude::*};

#[tokio::main]
async fn main() {
    pretty_env_logger::init();
    let handler = Update::filter_message().endpoint(|bot: Bot, message: Message| async move {
        bot.send_message("Hello!").chat_id(message.chat.id).await?;
        Ok::<(), teloxide::RequestError>(())
    });

    Dispatcher::builder(Bot::from_env(), handler)
        .error_handler(Arc::new(report_error))
        .build()
        .dispatch()
        .await;
}

async fn report_error(error: teloxide::RequestError, deps: DependencyMap) {
    log::error!("Could not handle update: {error}");
    let (Some(bot), Some(update)) = (deps.try_get::<Bot>(), deps.try_get::<Update>()) else {
        return;
    };
    if let Some(chat) = update.chat() {
        bot.send_message("Something went wrong. Please try again later.")
            .chat_id(chat.id)
            .await
            .log_on_error()
            .await;
    }
}
