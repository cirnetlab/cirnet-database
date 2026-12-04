use std::sync::Arc;

use sqlx::postgres::PgPoolOptions;
use sqlx::sqlite::SqlitePoolOptions;
use tokio::sync::Semaphore;

use crate::connection::{postgres_options, sqlite_snapshot_options, sqlite_write_options};
use crate::{DbError, Pool, WritePool};

impl Pool {
    /// Open a read-only existing database. The domain checks schema compatibility.
    ///
    /// SQLite requires a closed, consistent copy for the lifetime of this
    /// handle. The immutable connection cannot detect external changes.
    pub async fn open_readonly(url: &str) -> Result<Self, DbError> {
        let pool = if url.starts_with("sqlite:") {
            let options = sqlite_snapshot_options(url)?;
            let pool = SqlitePoolOptions::new()
                .connect_with(options)
                .await
                .map_err(|_| DbError::Unavailable)?;
            Pool::Sqlite(pool)
        } else {
            let options = postgres_options(url)?.options([("default_transaction_read_only", "on")]);
            let pool = PgPoolOptions::new()
                .after_connect(|connection, _| {
                    Box::pin(async move {
                        let read_only: bool = sqlx::query_scalar(
                            "SELECT current_setting('transaction_read_only')::boolean",
                        )
                        .fetch_one(connection)
                        .await?;
                        if !read_only {
                            return Err(sqlx::Error::Protocol(
                                "Database connection is not read-only".into(),
                            ));
                        }
                        Ok(())
                    })
                })
                .connect_with(options)
                .await
                .map_err(|_| DbError::Unavailable)?;
            Pool::Postgres(pool)
        };
        Ok(pool)
    }

    /// Check that the domain has exactly the expected Alembic revision.
    pub async fn require_alembic_revision(&self, expected: &str) -> Result<(), DbError> {
        let revisions: Vec<String> = match self {
            Pool::Postgres(pool) => {
                sqlx::query_scalar("SELECT version_num FROM alembic_version LIMIT 2")
                    .fetch_all(pool)
                    .await
            }
            Pool::Sqlite(pool) => {
                sqlx::query_scalar("SELECT version_num FROM alembic_version LIMIT 2")
                    .fetch_all(pool)
                    .await
            }
        }
        .map_err(|_| DbError::RevisionMismatch)?;
        if revisions.as_slice() != [expected] {
            return Err(DbError::RevisionMismatch);
        }
        Ok(())
    }

    /// Cleanly close this pool and wait for its active checkouts to finish.
    pub async fn close(&self) {
        match self {
            Pool::Postgres(pool) => pool.close().await,
            Pool::Sqlite(pool) => {
                pool.close().await;
                // SQLx 0.8.6 can return the last checkout to the idle queue
                // after close's final drain, while close awaits its permit.
                // No new checkout is possible once close has completed.
                if pool.size() != 0 {
                    pool.close().await;
                }
            }
        }
    }
}

impl WritePool {
    /// Connect without creating a database or changing schema.
    pub async fn open_existing(url: &str) -> Result<Self, DbError> {
        Self::open(url, false).await
    }

    /// Explicitly open a migration pool. SQLite may create the selected file.
    pub async fn open_for_migration(url: &str) -> Result<Self, DbError> {
        Self::open(url, true).await
    }

    pub async fn close(&self) {
        self.pool.close().await;
    }

    async fn open(url: &str, allow_create: bool) -> Result<Self, DbError> {
        let (pool, sqlite_writer) = if url.starts_with("sqlite:") {
            let options = sqlite_write_options(url, allow_create)?;
            let pool = SqlitePoolOptions::new()
                .connect_with(options)
                .await
                .map_err(|_| DbError::Unavailable)?;
            (Pool::Sqlite(pool), Some(Arc::new(Semaphore::new(1))))
        } else {
            let options = postgres_options(url)?;
            let pool = PgPoolOptions::new()
                .connect_with(options)
                .await
                .map_err(|_| DbError::Unavailable)?;
            (Pool::Postgres(pool), None)
        };
        Ok(Self {
            pool,
            sqlite_writer,
        })
    }

    /// Typed reads share the live pool and observe committed mutations.
    pub fn reads(&self) -> Pool {
        self.pool.clone()
    }
}
