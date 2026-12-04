//! Bounded database administration for an explicitly selected store.

use std::time::Duration;

use crate::DbError;

mod diagnostics;
mod maintenance;
mod output;
mod postgres;
mod sqlite;

pub use diagnostics::{health, inventory};
pub use maintenance::optimize;
pub use postgres::{backup_postgres, provision_postgres, restore_postgres};
pub use sqlite::{backup_sqlite, restore_sqlite};

const SQL_BUDGET: Duration = Duration::from_secs(30);
const TRANSFER_BUDGET: Duration = Duration::from_secs(300);

#[derive(Debug, thiserror::Error)]
pub enum AdminError {
    #[error(transparent)]
    Database(#[from] DbError),
    #[error("Invalid administration input")]
    InvalidInput,
    #[error("Database administration failed")]
    Failed,
    #[error("The administration deadline expired")]
    TimedOut,
    #[error("The output already exists or its parent is unavailable")]
    Destination,
    #[error("The database snapshot did not pass integrity checks")]
    Integrity,
    #[error("Schema inventory exceeded the supported limit")]
    InventoryLimit,
}

/// A read-only connectivity and schema inventory observation.
#[derive(Debug)]
pub struct Inventory {
    pub backend: &'static str,
    pub tables: Vec<String>,
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use sqlx::Connection;
    use tokio::time::timeout;

    use super::{AdminError, sqlite::open_sqlite};

    #[tokio::test]
    async fn long_sqlite_work_is_interrupted_inside_the_database() {
        let options = sqlx::sqlite::SqliteConnectOptions::new().in_memory(true);
        let deadline = Instant::now() + Duration::from_secs(1);
        let mut connection = open_sqlite(options, deadline, AdminError::Failed)
            .await
            .unwrap();
        let result = timeout(
            Duration::from_secs(5),
            sqlx::query_scalar::<_, i64>(
                "WITH RECURSIVE n(x) AS (
                    VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x < 1000000000
                 ) SELECT sum(x) FROM n",
            )
            .fetch_one(&mut connection),
        )
        .await
        .expect("SQLite VM did not honor its progress deadline");
        let error = result.unwrap_err();
        let code = error.as_database_error().and_then(|error| error.code());
        assert_eq!(code.as_deref(), Some("9")); // SQLITE_INTERRUPT
        connection.close().await.unwrap();
    }
}
