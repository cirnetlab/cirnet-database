use std::sync::Arc;

use sqlx::Transaction;
use tokio::time::timeout;

use crate::{DbError, Pool, TransactionRef, Tx, WritePool, WriteTransaction};

impl WritePool {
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
