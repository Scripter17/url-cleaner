//! [`CacheClient`].

use std::time::Duration;

use crate::prelude::*;

/// A connection to a SQLite cache.
///
/// TODO: Fix race condition.
/// # Examples
/// ```
/// use std::time::{Instant, Duration};
/// use url_cleaner_engine::prelude::*;
///
/// tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap().block_on(async {
///     let client = CacheClient::new(":memory:".parse().unwrap()).await;
///
///     let mut config = CacheConfig {
///         read : true,
///         write: true,
///         hide : false,
///     };
///
///     let duration = Duration::from_secs_f64(0.5);
///
///     let a = Instant::now();
///     assert_eq!(client.read("", "abc", config).await.unwrap(), None);
///     assert!(a.elapsed() < duration);
///
///     client.write("", "abc", Some("def"), duration, config).await.unwrap();
///
///     let a = Instant::now();
///     assert_eq!(client.read("", "abc", config).await.unwrap(), Some(Some("def".into())));
///     assert!(a.elapsed() < duration);
///
///     config.hide = true;
///
///     let a = Instant::now();
///     assert_eq!(client.read("", "abc", config).await.unwrap(), Some(Some("def".into())));
///     assert!(a.elapsed() > duration);
///
///     config.read = false;
///
///     let a = Instant::now();
///     assert_eq!(client.read("", "abc", config).await.unwrap(), None);
///     assert!(a.elapsed() < duration);
/// });
/// ```
#[derive(Debug, Clone)]
pub struct CacheClient {
    /// The [`sqlx::SqlitePool`].
    pub pool: sqlx::SqlitePool,
}

/// A wrapper for [`std::time::Duration`] to add SQL compatibility via [`f64`].
#[derive(Debug)]
struct DurationWrapper(std::time::Duration);

impl<'r, DB: sqlx::Database> sqlx::Decode<'r, DB> for DurationWrapper where f64: sqlx::Decode<'r, DB> {
    fn decode(value: <DB as sqlx::Database>::ValueRef<'r>) -> Result<DurationWrapper, Box<dyn std::error::Error + 'static + Send + Sync>> {
        Ok(Self(std::time::Duration::try_from_secs_f64(<f64 as sqlx::Decode<'r, DB>>::decode(value)?)?))
    }
}

impl<'q, DB: sqlx::Database> sqlx::Encode<'q, DB> for DurationWrapper where f64: sqlx::Encode<'q, DB> {
    fn encode_by_ref(&self, buf: &mut <DB as sqlx::Database>::ArgumentBuffer) -> Result<sqlx::encode::IsNull, Box<dyn std::error::Error + Sync + Send>> {
        <f64 as sqlx::Encode<'q, DB>>::encode_by_ref(&self.0.as_secs_f64(), buf)
    }
}

impl<DB: sqlx::Database> sqlx::Type<DB> for DurationWrapper where f64: sqlx::Type<DB> {
    fn type_info() -> <DB as sqlx::Database>::TypeInfo {
        <f64 as sqlx::Type<DB>>::type_info()
    }

    fn compatible(ty: &<DB as sqlx::Database>::TypeInfo) -> bool {
        <f64 as sqlx::Type<DB>>::compatible(ty)
    }
}

impl CacheClient {
    /// The query to initialize the database.
    pub const INIT: &str = r#"CREATE TABLE IF NOT EXISTS cache (
        subject  TEXT  NOT NULL,
        "key"    TEXT  NOT NULL,
        value    TEXT          ,
        duration FLOAT NOT NULL,
        UNIQUE(subject, "key") ON CONFLICT REPLACE
    )"#;

    /// The query to read from the database.
    pub const READ: &str = r#"SELECT value, duration FROM cache WHERE subject = $1 AND "key" = $2"#;

    /// The query to write to the database.
    pub const WRITE: &str = r#"INSERT INTO cache VALUES ($1, $2, $3, $4);"#;



    /// Make a new [`Self`] using the current runtime's [`tokio::runtime::Handle`].
    /// # Panics
    /// If called outside a Tokio runtime, panics.
    pub async fn new(target: CacheTarget) -> Self {
        Self {
            pool: sqlx::sqlite::SqlitePoolOptions::default().after_connect(|conn, _| Box::pin(async move {
                sqlx::query(Self::INIT).execute(conn).await?;

                Ok(())
            })).connect_lazy_with(target.options)
        }
    }

    /// Read an entry's value.
    ///
    /// If [`CacheConfig::read`] is [`false`], always immediately returns `Ok(None)`.
    ///
    /// If [`CacheConfig::hide`] is [`true`], a matching cache entry is found, and reading the cache took less time than that entry's `duration` column, sleeps for the remaining time.
    /// # Errors
    /// If interacting with the database returns an error, returns the error [`sqlx::Error`].
    pub async fn read(&self, subject: &str, key: &str, config: CacheConfig) -> Result<Option<Option<String>>, ReadFromCacheError> {
        if !config.read {
            return Ok(None);
        }

        let start = std::time::Instant::now();

        Ok(match sqlx::query_as(Self::READ).bind(subject).bind(key).fetch_optional(&self.pool).await? {
            Some((value, DurationWrapper(duration))) => {
                if config.hide && let Some(remainder) = duration.checked_sub(start.elapsed()) {
                    tokio::time::sleep(remainder).await;
                }

                Some(value)
            },
            None => None
        })
    }

    /// Write an entry.
    ///
    /// If [`CacheConfig::read`] is [`false`], always immediately returns `Ok(())`.
    /// # Errors
    /// If interacting with the database returns an error, returns the error [`sqlx::Error`].
    pub async fn write(&self, subject: &str, key: &str, value: Option<&str>, duration: Duration, config: CacheConfig) -> Result<(), WriteToCacheError> {
        if !config.write {
            return Ok(());
        }

        sqlx::query(Self::WRITE)
            .bind(subject).bind(key).bind(value).bind(DurationWrapper(duration))
            .execute(&self.pool).await?;

        Ok(())
    }
}
