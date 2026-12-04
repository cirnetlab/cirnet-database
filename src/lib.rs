//! Backend-specific pools and transactions for trusted Rust persistence adapters.

use std::sync::Arc;

use sqlx::Transaction;
use sqlx::postgres::{PgConnection, PgPool, Postgres};
use sqlx::sqlite::{Sqlite, SqliteConnection, SqlitePool};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

mod connection;
mod pool;
mod transaction;

pub mod admin;
pub mod lock;
pub mod migration;

// Define the public error at the crate root, alongside the public pool and transaction types.
include!("error.rs");

/// Backend-specific pool for a trusted Rust adapter.
#[derive(Clone)]
pub enum Pool {
    Postgres(PgPool),
    Sqlite(SqlitePool),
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
