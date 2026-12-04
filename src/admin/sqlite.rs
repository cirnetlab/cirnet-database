use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use sqlx::{ConnectOptions, Connection, SqliteConnection};
use tokio::time::timeout;

use super::output::Output;
use super::{AdminError, SQL_BUDGET, TRANSFER_BUDGET};
use crate::connection::{sqlite_options, sqlite_snapshot_options};

fn sqlite_url(path: &Path) -> Result<String, AdminError> {
    let name = path.to_str().ok_or(AdminError::InvalidInput)?;
    if name.contains(['?', '#', '%']) {
        return Err(AdminError::InvalidInput);
    }
    Ok(format!("sqlite:///{}", name.replace('\\', "/")))
}

async fn check_sqlite(path: &Path) -> Result<(), AdminError> {
    let deadline = Instant::now() + SQL_BUDGET;
    let options = sqlite_snapshot_options(&sqlite_url(path)?)?;
    let mut connection = open_sqlite(options, deadline).await?;
    let verdict: Vec<String> = sqlx::query_scalar("PRAGMA integrity_check(1)")
        .fetch_all(&mut connection)
        .await
        .map_err(|_| AdminError::Integrity)?;
    connection.close().await.map_err(|_| AdminError::Failed)?;
    if verdict.as_slice() != ["ok"] {
        return Err(AdminError::Integrity);
    }
    Ok(())
}

/// Capture a consistent SQLite snapshot with the engine's online copy command.
pub async fn backup_sqlite(url: &str, destination: &Path) -> Result<(), AdminError> {
    if !url.starts_with("sqlite:") {
        return Err(AdminError::InvalidInput);
    }
    copy_sqlite(url, destination, false).await
}

/// Restore a closed SQLite snapshot to an absent destination.
pub async fn restore_sqlite(source: &Path, destination: &Path) -> Result<(), AdminError> {
    if !source.is_absolute() || !source.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return Err(AdminError::InvalidInput);
    }
    copy_sqlite(&sqlite_url(source)?, destination, true).await
}

async fn copy_sqlite(
    url: &str,
    destination: &Path,
    require_closed: bool,
) -> Result<(), AdminError> {
    require_no_sidecars(destination)?;
    let output = Output::new(destination)?;
    if require_closed {
        sqlite_snapshot_options(url)?;
    }
    let options = sqlite_options(url)?
        .read_only(true)
        .create_if_missing(false)
        .in_memory(false)
        .immutable(false)
        .disable_statement_logging();
    if !options.get_filename().is_file() {
        return Err(AdminError::InvalidInput);
    }
    let deadline = Instant::now() + TRANSFER_BUDGET;
    let path = output.temporary.to_str().ok_or(AdminError::InvalidInput)?;
    let mut source = open_sqlite(options, deadline).await?;
    let copied = sqlx::query("VACUUM main INTO $1")
        .bind(path)
        .execute(&mut source)
        .await;
    source.close().await.map_err(|_| AdminError::Failed)?;
    if Instant::now() >= deadline {
        return Err(AdminError::TimedOut);
    }
    copied.map_err(|_| AdminError::Failed)?;
    check_sqlite(&output.temporary).await?;
    require_no_sidecars(destination)?;
    output.publish()
}

// SQLx runs SQLite on its own thread. Abort long VM work there and close
// the connection before the caller retires the output reservation.
pub(super) async fn open_sqlite(
    options: sqlx::sqlite::SqliteConnectOptions,
    deadline: Instant,
) -> Result<SqliteConnection, AdminError> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(AdminError::TimedOut);
    }
    let options = options.busy_timeout(remaining.min(Duration::from_secs(5)));
    let mut connection = timeout(remaining, SqliteConnection::connect_with(&options))
        .await
        .map_err(|_| AdminError::TimedOut)?
        .map_err(|_| AdminError::Failed)?;
    connection
        .lock_handle()
        .await
        .map_err(|_| AdminError::Failed)?
        .set_progress_handler(1000, move || Instant::now() < deadline);
    Ok(connection)
}

fn require_no_sidecars(path: &Path) -> Result<(), AdminError> {
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut name = path.as_os_str().to_os_string();
        name.push(suffix);
        if !fs::symlink_metadata(name)
            .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
        {
            return Err(AdminError::Destination);
        }
    }
    Ok(())
}
