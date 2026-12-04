use std::future::Future;

use crate::{DbError, TransactionRef, WritePool, WriteTransaction};

const VERSION_DDL: &str = "CREATE TABLE alembic_version (
    version_num VARCHAR(32) NOT NULL,
    CONSTRAINT alembic_version_pkc PRIMARY KEY (version_num)
)";

pub trait AlembicMigrations {
    type Error;

    /// Ordered domain-owned revision names.
    fn revisions(&self) -> &'static [&'static str];
    /// Domain-owned PostgreSQL advisory transaction lock.
    fn lock_key(&self) -> i64;
    /// Apply the selected revision inside the runner's transaction.
    fn apply<'a>(
        &'a self,
        tx: &'a mut WriteTransaction,
        index: usize,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send + 'a;
}

#[derive(Debug, thiserror::Error)]
pub enum MigrationFailure<E> {
    #[error("Unknown or branched database revision")]
    UnknownRevision,
    #[error("Another database migration is active")]
    Busy,
    #[error("Could not update the database revision")]
    Database,
    #[error(transparent)]
    Db(#[from] DbError),
    #[error("A domain migration failed")]
    Step(E),
}

#[derive(Debug)]
pub struct MigrationReport {
    pub from: Option<&'static str>,
    pub to: &'static str,
    pub applied: usize,
}

macro_rules! on_connection {
    ($tx:expr, |$connection:ident| $query:expr) => {
        match $tx.connection() {
            TransactionRef::Postgres($connection) => $query,
            TransactionRef::Sqlite($connection) => $query,
        }
    };
}

pub async fn migrate<C: AlembicMigrations>(
    url: &str,
    chain: &C,
) -> Result<MigrationReport, MigrationFailure<C::Error>> {
    let revisions = chain.revisions();
    let to = *revisions.last().ok_or(MigrationFailure::UnknownRevision)?;
    let pool = WritePool::open_for_migration(url).await?;
    let result = async {
        let mut tx = pool.begin().await?;
        match apply(&mut tx, chain, revisions, to).await {
            Ok(report) => {
                tx.commit().await?;
                Ok(report)
            }
            Err(error) => {
                tx.rollback().await?;
                Err(error)
            }
        }
    }
    .await;
    pool.close().await;
    result
}

async fn apply<C: AlembicMigrations>(
    tx: &mut WriteTransaction,
    chain: &C,
    revisions: &'static [&'static str],
    to: &'static str,
) -> Result<MigrationReport, MigrationFailure<C::Error>> {
    if let TransactionRef::Postgres(connection) = tx.connection() {
        let acquired: bool = sqlx::query_scalar("SELECT pg_try_advisory_xact_lock($1)")
            .bind(chain.lock_key())
            .fetch_one(connection)
            .await
            .map_err(|_| MigrationFailure::Database)?;
        if !acquired {
            return Err(MigrationFailure::Busy);
        }
    }
    let mut has_marker = tx
        .table_exists("alembic_version")
        .await
        .map_err(|_| MigrationFailure::Database)?;
    let current: Vec<String> = if has_marker {
        on_connection!(tx, |c| sqlx::query_scalar(
            "SELECT version_num FROM alembic_version LIMIT 2"
        )
        .fetch_all(c)
        .await)
        .map_err(|_| MigrationFailure::Database)?
    } else {
        Vec::new()
    };
    let index = match current.as_slice() {
        [] => None,
        [revision] => Some(
            revisions
                .iter()
                .position(|known| *known == revision)
                .ok_or(MigrationFailure::UnknownRevision)?,
        ),
        _ => return Err(MigrationFailure::UnknownRevision),
    };
    let from = index.map(|index| revisions[index]);
    let start = index.map_or(0, |index| index + 1);
    let mut previous = from;
    for (index, &revision) in revisions.iter().enumerate().skip(start) {
        chain
            .apply(tx, index)
            .await
            .map_err(MigrationFailure::Step)?;
        if !has_marker {
            on_connection!(tx, |c| sqlx::query(VERSION_DDL)
                .execute(c)
                .await
                .map(|result| result.rows_affected()))
            .map_err(|_| MigrationFailure::Database)?;
            has_marker = true;
        }
        let rows = if let Some(old) = previous {
            on_connection!(tx, |c| sqlx::query(
                "UPDATE alembic_version SET version_num = $1 WHERE version_num = $2"
            )
            .bind(revision)
            .bind(old)
            .execute(c)
            .await
            .map(|result| result.rows_affected()))
        } else {
            on_connection!(tx, |c| sqlx::query(
                "INSERT INTO alembic_version (version_num) VALUES ($1)"
            )
            .bind(revision)
            .execute(c)
            .await
            .map(|result| result.rows_affected()))
        }
        .map_err(|_| MigrationFailure::Database)?;
        if rows != 1 {
            return Err(MigrationFailure::UnknownRevision);
        }
        previous = Some(revision);
    }
    Ok(MigrationReport {
        from,
        to,
        applied: revisions.len() - start,
    })
}

impl WriteTransaction {
    /// Inspect a single table in the current database schema.
    pub async fn table_exists(&mut self, name: &str) -> Result<bool, DbError> {
        match self.connection() {
            TransactionRef::Postgres(connection) => {
                sqlx::query_scalar(
                    "SELECT EXISTS (SELECT 1
                 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                 WHERE n.nspname = current_schema() AND c.relname = $1
                   AND c.relkind IN ('r', 'p'))",
                )
                .bind(name)
                .fetch_one(connection)
                .await
            }
            TransactionRef::Sqlite(connection) => sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = $1)",
            )
            .bind(name)
            .fetch_one(connection)
            .await,
        }
        .map_err(|_| DbError::QueryFailed)
    }
}
