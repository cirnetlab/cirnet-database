use std::time::{Duration, Instant};

use tokio::time::timeout;

use super::{AdminError, Inventory, SQL_BUDGET};
use crate::Pool;

const MAX_TABLES: usize = 4096;

/// Check read-only connectivity and return the latency of one fixed query.
pub async fn health(url: &str) -> Result<Duration, AdminError> {
    timeout(SQL_BUDGET, async {
        let db = Pool::open_readonly(url).await?;
        let clock = Instant::now();
        let result: i32 = match &db {
            Pool::Sqlite(pool) => sqlx::query_scalar("SELECT 1").fetch_one(pool).await,
            Pool::Postgres(pool) => sqlx::query_scalar("SELECT 1").fetch_one(pool).await,
        }
        .map_err(|_| AdminError::Failed)?;
        let elapsed = clock.elapsed();
        db.close().await;
        if result != 1 {
            return Err(AdminError::Failed);
        }
        Ok(elapsed)
    })
    .await
    .map_err(|_| AdminError::TimedOut)?
}

pub async fn inventory(url: &str) -> Result<Inventory, AdminError> {
    timeout(SQL_BUDGET, async {
        let db = Pool::open_readonly(url).await?;
        let limit = (MAX_TABLES + 1) as i64;
        let (backend, tables) = match &db {
            Pool::Sqlite(pool) => (
                "sqlite",
                sqlx::query_scalar("SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY name LIMIT $1")
                    .bind(limit).fetch_all(pool).await,
            ),
            Pool::Postgres(pool) => (
                "postgres",
                sqlx::query_scalar("SELECT tablename::text FROM pg_tables WHERE schemaname = current_schema() ORDER BY tablename LIMIT $1")
                    .bind(limit).fetch_all(pool).await,
            ),
        };
        let tables: Vec<String> = tables.map_err(|_| AdminError::Failed)?;
        db.close().await;
        if tables.len() > MAX_TABLES {
            return Err(AdminError::InventoryLimit);
        }
        Ok(Inventory { backend, tables })
    }).await.map_err(|_| AdminError::TimedOut)?
}
