use tokio::time::timeout;

use super::{AdminError, SQL_BUDGET};
use crate::{Pool, WritePool};

/// Run the backend's planner maintenance on an existing database.
pub async fn optimize(url: &str) -> Result<(), AdminError> {
    timeout(SQL_BUDGET, async {
        let db = WritePool::open_existing(url).await?;
        match db.reads() {
            Pool::Sqlite(pool) => sqlx::query("PRAGMA optimize")
                .execute(&pool)
                .await
                .map(|_| ()),
            Pool::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(|_| AdminError::Failed)?;
                sqlx::query("SET LOCAL statement_timeout = '25s'")
                    .execute(&mut *tx)
                    .await
                    .map_err(|_| AdminError::Failed)?;
                sqlx::query("ANALYZE")
                    .execute(&mut *tx)
                    .await
                    .map_err(|_| AdminError::Failed)?;
                tx.commit().await
            }
        }
        .map_err(|_| AdminError::Failed)
    })
    .await
    .map_err(|_| AdminError::TimedOut)?
}
