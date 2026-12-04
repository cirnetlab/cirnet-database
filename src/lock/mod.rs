//! Dedicated session and file locks for an exact database identity.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

mod postgres;
mod sqlite;

use postgres::PostgresAuthority;
use sqlite::SqliteAuthority;

/// The owning domain selects a stable lock key, file suffix and deadline.
#[derive(Clone, Copy)]
pub struct LockSpec {
    pub postgres_key: i64,
    pub sqlite_suffix: &'static str,
    pub deadline: Duration,
}

#[derive(Debug, thiserror::Error)]
pub enum LockError {
    #[error("Unsupported database lock URL")]
    InvalidUrl,
    #[error("The database lock is already held")]
    Busy,
    #[error("Unsafe database or lock file identity")]
    UnsafeIdentity,
    #[error("Database lock unavailable")]
    Unavailable,
    #[error("Database lock was lost")]
    Lost,
}

pub struct DatabaseLock {
    backend: Backend,
    lost: AtomicBool,
}

enum Backend {
    Postgres(PostgresAuthority),
    Sqlite(SqliteAuthority),
}

impl DatabaseLock {
    /// Acquire the selected lock and verify it on the same session.
    pub async fn acquire(database_url: &str, spec: LockSpec) -> Result<Self, LockError> {
        if spec.deadline.is_zero()
            || !spec.sqlite_suffix.starts_with('.')
            || spec.sqlite_suffix.len() < 2
            || !spec.sqlite_suffix[1..]
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
        {
            return Err(LockError::InvalidUrl);
        }
        let backend = if database_url.starts_with("sqlite:") {
            Backend::Sqlite(SqliteAuthority::acquire(database_url, spec.sqlite_suffix)?)
        } else {
            Backend::Postgres(PostgresAuthority::acquire(database_url, spec).await?)
        };
        let authority = Self {
            backend,
            lost: AtomicBool::new(false),
        };
        authority.check().await?;
        Ok(authority)
    }

    /// Check the original lock. A failed proof is sticky and never opens a new session.
    pub async fn check(&self) -> Result<(), LockError> {
        if self.is_lost() {
            return Err(LockError::Lost);
        }
        let held = match &self.backend {
            Backend::Postgres(authority) => authority.held().await,
            Backend::Sqlite(authority) => authority.held(),
        };
        if !held {
            self.lost.store(true, Ordering::Release);
        }
        if self.is_lost() {
            Err(LockError::Lost)
        } else {
            Ok(())
        }
    }

    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Acquire)
    }
}
