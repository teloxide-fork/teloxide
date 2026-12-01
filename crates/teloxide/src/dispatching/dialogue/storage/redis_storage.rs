use super::{serializer::Serializer, Storage, StorageKeysError};
use deadpool_redis::{redis, CreatePoolError, PoolError, Runtime};
use futures::future::BoxFuture;
use redis::AsyncCommands;
use serde::{de::DeserializeOwned, Serialize};
use std::{
    collections::HashSet,
    convert::Infallible,
    fmt::{Debug, Display},
    sync::Arc,
};
use teloxide_core::types::ChatId;
use thiserror::Error;

/// An error returned from [`RedisStorage`].
#[derive(Debug, Error)]
pub enum RedisStorageError<SE>
where
    SE: Debug + Display,
{
    #[error("parsing/serializing error: {0}")]
    SerdeError(SE),

    #[error("error from Redis: {0}")]
    RedisError(#[from] redis::RedisError),

    #[error("error creating redis pool: {0}")]
    CreatePoolError(#[from] CreatePoolError),

    #[error("redis pool error: {0}")]
    PoolError(#[from] PoolError),

    /// Returned from [`RedisStorage::remove_dialogue`].
    #[error("row not found")]
    DialogueNotFound,
}

/// A dialogue storage based on [Redis](https://redis.io/).
///
/// Dialogue keys are unprefixed decimal chat IDs. Use a dedicated Redis
/// database if other applications also store data under numeric keys: key
/// enumeration cannot distinguish those keys from dialogue keys.
pub struct RedisStorage<S> {
    pool: deadpool_redis::Pool,
    serializer: S,
}

impl<S> RedisStorage<S> {
    pub async fn open(
        url: &str,
        serializer: S,
    ) -> Result<Arc<Self>, RedisStorageError<Infallible>> {
        let config = deadpool_redis::Config::from_url(url);
        let pool = config.create_pool(Some(Runtime::Tokio1))?;

        Ok(Arc::new(Self { pool, serializer }))
    }
}

impl<S, D> Storage<D> for RedisStorage<S>
where
    S: Send + Sync + Serializer<D> + 'static,
    D: Send + Serialize + DeserializeOwned + 'static,
    <S as Serializer<D>>::Error: Debug + Display,
{
    type Error = RedisStorageError<<S as Serializer<D>>::Error>;

    fn remove_dialogue(
        self: Arc<Self>,
        ChatId(chat_id): ChatId,
    ) -> BoxFuture<'static, Result<(), Self::Error>> {
        Box::pin(async move {
            let mut conn = self.pool.get().await?;

            let deleted_rows_count =
                redis::pipe().atomic().del(chat_id).query_async(&mut conn).await?;

            if let redis::Value::Array(values) = deleted_rows_count {
                // False positive
                #[allow(clippy::collapsible_match)]
                if let redis::Value::Int(deleted_rows_count) = values[0] {
                    match deleted_rows_count {
                        0 => return Err(RedisStorageError::DialogueNotFound),
                        _ => return Ok(()),
                    }
                }
            }

            unreachable!("Must return redis::Value::Bulk(redis::Value::Int(_))");
        })
    }

    fn update_dialogue(
        self: Arc<Self>,
        ChatId(chat_id): ChatId,
        dialogue: D,
    ) -> BoxFuture<'static, Result<(), Self::Error>> {
        Box::pin(async move {
            let dialogue =
                self.serializer.serialize(&dialogue).map_err(RedisStorageError::SerdeError)?;
            () = self.pool.get().await?.set::<_, Vec<u8>, _>(chat_id, dialogue).await?;
            Ok(())
        })
    }

    fn get_dialogue(
        self: Arc<Self>,
        ChatId(chat_id): ChatId,
    ) -> BoxFuture<'static, Result<Option<D>, Self::Error>> {
        Box::pin(async move {
            self.pool
                .get()
                .await?
                .get::<_, Option<Vec<u8>>>(chat_id)
                .await?
                .map(|d| self.serializer.deserialize(&d).map_err(RedisStorageError::SerdeError))
                .transpose()
        })
    }

    fn keys(
        self: Arc<Self>,
    ) -> BoxFuture<'static, Result<HashSet<ChatId>, StorageKeysError<Self::Error>>> {
        Box::pin(async move {
            let mut conn = self
                .pool
                .get()
                .await
                .map_err(|err| StorageKeysError::Backend(RedisStorageError::from(err)))?;
            let mut cursor = 0u64;
            let mut ids = HashSet::new();
            loop {
                // Use SCAN instead of blocking Redis with KEYS, and propagate errors
                // from every page before returning the result.
                let (next, keys): (u64, Vec<Vec<u8>>) = redis::cmd("SCAN")
                    .arg(cursor)
                    .query_async(&mut conn)
                    .await
                    .map_err(|err| StorageKeysError::Backend(RedisStorageError::from(err)))?;
                for key in keys {
                    if let Some(id) = std::str::from_utf8(&key)
                        .ok()
                        .and_then(|key| key.parse::<i64>().ok().filter(|id| id.to_string() == key))
                    {
                        ids.insert(ChatId(id));
                    }
                }
                if next == 0 {
                    return Ok(ids);
                }
                cursor = next;
            }
        })
    }
}
