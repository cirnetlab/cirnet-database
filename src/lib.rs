//! Backend-specific pools and transactions for trusted Rust persistence adapters.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sqlx::postgres::{PgConnectOptions, PgConnection, PgPool, PgPoolOptions, Postgres};
use sqlx::sqlite::{Sqlite, SqliteConnectOptions, SqliteConnection, SqlitePool, SqlitePoolOptions};
use sqlx::{ConnectOptions, Transaction};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::timeout;

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("Unsupported database URL")]
    InvalidUrl,
    #[error("Database unavailable")]
    Unavailable,
    #[error("SQLite requires a closed, consistent database copy")]
    UnsafeSnapshot,
    #[error("Unsupported database revision")]
    RevisionMismatch,
    #[error("Database read failed")]
    QueryFailed,
}

/// Backend-specific pool for a trusted Rust adapter.
#[derive(Clone)]
pub enum Pool {
    Postgres(PgPool),
    Sqlite(SqlitePool),
}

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
            Pool::Sqlite(pool) => pool.close().await,
        }
    }
}

pub(crate) fn postgres_options(url: &str) -> Result<PgConnectOptions, DbError> {
    let normalized;
    let url = if let Some(rest) = url.strip_prefix("postgresql+psycopg://") {
        normalized = format!("postgresql://{rest}");
        &normalized
    } else if url.starts_with("postgresql://") || url.starts_with("postgres://") {
        url
    } else {
        return Err(DbError::InvalidUrl);
    };
    url.parse::<PgConnectOptions>()
        .map(ConnectOptions::disable_statement_logging)
        .map_err(|_| DbError::InvalidUrl)
}

pub(crate) fn sqlite_options(url: &str) -> Result<SqliteConnectOptions, DbError> {
    let normalized;
    let url = if let Some(filename) = url.strip_prefix("sqlite:///") {
        normalized = format!("sqlite://{filename}");
        &normalized
    } else {
        url
    };
    url.parse().map_err(|_| DbError::InvalidUrl)
}

fn sqlite_snapshot_options(url: &str) -> Result<SqliteConnectOptions, DbError> {
    // SQLAlchemy's third slash separates the driver from the filename.
    // SQLx uses two slashes and treats the remaining path verbatim.
    let options = sqlite_options(url)?;
    let path = fs::canonicalize(options.get_filename()).map_err(|_| DbError::Unavailable)?;
    if !path.is_file() {
        return Err(DbError::Unavailable);
    }

    let wal = sidecar(&path, "-wal");
    if sidecar_size(&wal)? != 0 {
        return Err(DbError::UnsafeSnapshot);
    }
    let journal = sidecar(&path, "-journal");
    if sidecar_size(&journal)? != 0 {
        let mut header = [0u8; 8];
        File::open(journal)
            .and_then(|mut file| file.read_exact(&mut header))
            .map_err(|_| DbError::UnsafeSnapshot)?;
        // SQLite PERSIST mode can retain a journal whose header was zeroed
        // at commit. A nonzero header requires recovery before copying.
        if header != [0; 8] {
            return Err(DbError::UnsafeSnapshot);
        }
    }
    Ok(options
        .read_only(true)
        .create_if_missing(false)
        .in_memory(false)
        .immutable(true)
        .pragma("query_only", "ON")
        .disable_statement_logging())
}

fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    name.into()
}

fn sidecar_size(path: &Path) -> Result<u64, DbError> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => Ok(metadata.len()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(0),
        _ => Err(DbError::UnsafeSnapshot),
    }
}

/// A writable pool whose SQLite writer permit is shared by all clones.
#[derive(Clone)]
pub struct WritePool {
    pool: Pool,
    sqlite_writer: Option<Arc<Semaphore>>,
}

/// A transaction with its SQLite writer permit held through commit or rollback.
pub struct WriteTransaction {
    // Drop the SQLx transaction before releasing the writer permit.
    inner: Tx,
    _sqlite_writer: Option<OwnedSemaphorePermit>,
}

enum Tx {
    Postgres(Transaction<'static, Postgres>),
    Sqlite(Transaction<'static, Sqlite>),
}

/// A typed connection borrowed for the lifetime of its owning transaction.
pub enum TransactionRef<'a> {
    Postgres(&'a mut PgConnection),
    Sqlite(&'a mut SqliteConnection),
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

    pub async fn begin(&self) -> Result<WriteTransaction, DbError> {
        let (inner, writer) = match &self.pool {
            Pool::Postgres(pool) => (
                Tx::Postgres(
                    pool.begin_with("BEGIN ISOLATION LEVEL READ COMMITTED READ WRITE")
                        .await
                        .map_err(|_| DbError::QueryFailed)?,
                ),
                None,
            ),
            Pool::Sqlite(pool) => {
                let gate = self.sqlite_writer.as_ref().ok_or(DbError::QueryFailed)?;
                // Waiting for the writer and checking out a connection share
                // the original pool acquisition budget. Reads skip this gate.
                let (writer, connection) = timeout(pool.options().get_acquire_timeout(), async {
                    let writer = Arc::clone(gate)
                        .acquire_owned()
                        .await
                        .map_err(|_| DbError::QueryFailed)?;
                    let connection = pool.acquire().await.map_err(|_| DbError::QueryFailed)?;
                    Ok::<_, DbError>((writer, connection))
                })
                .await
                .map_err(|_| DbError::QueryFailed)??;
                // Keep SQLite's driver-level lock and busy timeout for other pools.
                let tx = Transaction::begin(connection, Some("BEGIN IMMEDIATE".into()))
                    .await
                    .map_err(|_| DbError::QueryFailed)?;
                (Tx::Sqlite(tx), Some(writer))
            }
        };
        Ok(WriteTransaction {
            inner,
            _sqlite_writer: writer,
        })
    }
}

impl WriteTransaction {
    pub fn is_postgres(&self) -> bool {
        matches!(&self.inner, Tx::Postgres(_))
    }

    pub fn connection(&mut self) -> TransactionRef<'_> {
        match &mut self.inner {
            Tx::Postgres(tx) => TransactionRef::Postgres(tx),
            Tx::Sqlite(tx) => TransactionRef::Sqlite(tx),
        }
    }

    pub async fn commit(self) -> Result<(), DbError> {
        let Self {
            inner,
            _sqlite_writer,
        } = self;
        match inner {
            Tx::Postgres(tx) => tx.commit().await,
            Tx::Sqlite(tx) => tx.commit().await,
        }
        .map_err(|_| DbError::QueryFailed)
    }

    pub async fn rollback(self) -> Result<(), DbError> {
        let Self {
            inner,
            _sqlite_writer,
        } = self;
        match inner {
            Tx::Postgres(tx) => tx.rollback().await,
            Tx::Sqlite(tx) => tx.rollback().await,
        }
        .map_err(|_| DbError::QueryFailed)
    }
}

fn sqlite_write_options(url: &str, allow_create: bool) -> Result<SqliteConnectOptions, DbError> {
    if let Some((_, parameters)) = url.split_once('?') {
        let incompatible =
            url::form_urlencoded::parse(parameters.as_bytes()).any(|(key, value)| {
                matches!(
                    (key.as_ref(), value.as_ref()),
                    ("mode", "ro" | "memory") | ("immutable", "true" | "1")
                )
            });
        if incompatible {
            return Err(DbError::InvalidUrl);
        }
    }
    let options = sqlite_options(url)?;
    let filename = options.get_filename();
    if filename.as_os_str().is_empty()
        || filename
            .to_string_lossy()
            .starts_with("file:sqlx-in-memory-")
    {
        return Err(DbError::InvalidUrl);
    }
    if !allow_create && !filename.is_file() {
        return Err(DbError::Unavailable);
    }
    Ok(options
        .create_if_missing(allow_create)
        .foreign_keys(true)
        .disable_statement_logging())
}

pub mod lock;
pub mod migration;

pub mod admin;
