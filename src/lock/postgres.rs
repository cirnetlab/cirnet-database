use sqlx::Connection;
use sqlx::postgres::PgConnection;
use tokio::sync::Mutex;
use tokio::time::timeout;

use super::{LockError, LockSpec};
use crate::connection::postgres_options;

pub(super) struct PostgresAuthority {
    connection: Mutex<PgConnection>,
    pid: i32,
    spec: LockSpec,
}

impl PostgresAuthority {
    pub(super) async fn acquire(url: &str, spec: LockSpec) -> Result<Self, LockError> {
        let options = postgres_options(url).map_err(|_| LockError::InvalidUrl)?;
        timeout(spec.deadline, async {
            // A dedicated session is deliberately not returned to a pool and
            // will never be replaced if its transport or backend fails.
            let mut connection = PgConnection::connect_with(&options)
                .await
                .map_err(|_| LockError::Unavailable)?;
            let (pid, acquired): (i32, bool) =
                sqlx::query_as("SELECT pg_backend_pid(), pg_try_advisory_lock($1)")
                    .bind(spec.postgres_key)
                    .fetch_one(&mut connection)
                    .await
                    .map_err(|_| LockError::Unavailable)?;
            if !acquired {
                return Err(LockError::Busy);
            }
            Ok(Self {
                connection: Mutex::new(connection),
                pid,
                spec,
            })
        })
        .await
        .map_err(|_| LockError::Unavailable)?
    }

    pub(super) async fn held(&self) -> bool {
        matches!(
            timeout(self.spec.deadline, async {
                let mut connection = self.connection.lock().await;
                sqlx::query_scalar(
                    "SELECT pg_backend_pid() = $1 AND EXISTS (
                         SELECT 1 FROM pg_locks
                         WHERE locktype = 'advisory' AND pid = $1 AND granted
                           AND mode = 'ExclusiveLock' AND objsubid = 1
                           AND classid::bigint = $2 AND objid::bigint = $3
                     )",
                )
                .bind(self.pid)
                .bind((self.spec.postgres_key >> 32) & 0xffff_ffff)
                .bind(self.spec.postgres_key & 0xffff_ffff)
                .fetch_one(&mut *connection)
                .await
            })
            .await,
            Ok(Ok(true))
        )
    }
}
