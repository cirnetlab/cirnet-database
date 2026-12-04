use std::time::{Duration, Instant};

use sqlx::Connection;
use tokio::time::timeout;

use super::sqlite::open_sqlite;
use super::{AdminError, SQL_BUDGET};
use crate::connection::sqlite_write_options;
use crate::{DbError, Pool, WritePool};

/// Run the backend's planner maintenance on an existing database.
pub async fn optimize(url: &str) -> Result<(), AdminError> {
    if url.starts_with("sqlite:") {
        return sqlite_maintenance(url, SQL_BUDGET, "PRAGMA optimize").await;
    }
    timeout(SQL_BUDGET, async {
        let db = WritePool::open_existing(url).await?;
        let Pool::Postgres(pool) = db.reads() else {
            unreachable!("PostgreSQL maintenance requires PostgreSQL");
        };
        let mut tx = pool.begin().await.map_err(|_| AdminError::Failed)?;
        sqlx::query("SET LOCAL statement_timeout = '25s'")
            .execute(&mut *tx)
            .await
            .map_err(|_| AdminError::Failed)?;
        sqlx::query("ANALYZE")
            .execute(&mut *tx)
            .await
            .map_err(|_| AdminError::Failed)?;
        tx.commit().await.map_err(|_| AdminError::Failed)
    })
    .await
    .map_err(|_| AdminError::TimedOut)?
}

async fn sqlite_maintenance(
    url: &str,
    budget: Duration,
    statement: &str,
) -> Result<(), AdminError> {
    let deadline = Instant::now() + budget;
    let options = sqlite_write_options(url, false)?;
    let mut connection = open_sqlite(options, deadline, DbError::Unavailable.into()).await?;
    let result = sqlx::query(statement).execute(&mut connection).await;
    let closed = connection.close().await;
    if Instant::now() >= deadline {
        return Err(AdminError::TimedOut);
    }
    result.map_err(|_| AdminError::Failed)?;
    closed.map_err(|_| AdminError::Failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sqlite_maintenance_deadline_closes_worker_before_return() {
        use sqlx::sqlite::{SqliteConnectOptions, SqliteConnection};
        use sqlx::{ConnectOptions, Connection};

        let directory =
            std::env::temp_dir().join(format!("cirnet-maintenance-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("maintenance.sqlite");
        let url = format!("sqlite:///{}", path.to_string_lossy().replace('\\', "/"));
        let options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true);
        let mut fixture = SqliteConnection::connect_with(&options).await.unwrap();
        sqlx::query("CREATE TABLE records (value INTEGER)")
            .execute(&mut fixture)
            .await
            .unwrap();
        fixture.close().await.unwrap();

        let start = std::time::Instant::now();
        let result = sqlite_maintenance(
            &url,
            Duration::from_millis(200),
            "BEGIN IMMEDIATE;
             WITH RECURSIVE n(x) AS (
               VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x < 1000000000
             ) INSERT INTO records SELECT sum(x) FROM n;
             COMMIT",
        )
        .await;
        assert!(matches!(result, Err(AdminError::TimedOut)));
        assert!(start.elapsed() < Duration::from_secs(5));

        // A surviving SQLite VM holds the write lock on all supported hosts.
        let mut verifier = options
            .create_if_missing(false)
            .busy_timeout(Duration::ZERO)
            .disable_statement_logging()
            .connect()
            .await
            .unwrap();
        sqlx::query("BEGIN IMMEDIATE")
            .execute(&mut verifier)
            .await
            .unwrap();
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM records")
            .fetch_one(&mut verifier)
            .await
            .unwrap();
        assert_eq!(count, 0);
        sqlx::query("ROLLBACK")
            .execute(&mut verifier)
            .await
            .unwrap();
        verifier.close().await.unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }
}
