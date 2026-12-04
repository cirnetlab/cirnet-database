//! Bounded database administration for an explicitly selected store.

use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use sqlx::postgres::PgConnection;
use sqlx::{ConnectOptions, Connection, Executor, SqliteConnection};
use tokio::process::Command;
use tokio::time::timeout;
use url::Url;
use uuid::Uuid;

use crate::{DbError, Pool, WritePool, postgres_options, sqlite_options};

const MAX_TABLES: usize = 4096;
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

struct Output {
    temporary: PathBuf,
    destination: PathBuf,
}

impl Output {
    fn new(destination: &Path) -> Result<Self, AdminError> {
        if !destination.is_absolute() || destination.symlink_metadata().is_ok() {
            return Err(AdminError::Destination);
        }
        let parent = destination.parent().ok_or(AdminError::Destination)?;
        if !parent.is_dir() {
            return Err(AdminError::Destination);
        }
        let temporary = parent.join(format!(".cirnet-{}.partial", Uuid::new_v4()));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        options
            .open(&temporary)
            .map_err(|_| AdminError::Destination)?;
        Ok(Self {
            temporary,
            destination: destination.into(),
        })
    }

    fn publish(self) -> Result<(), AdminError> {
        OpenOptions::new()
            .write(true)
            .open(&self.temporary)
            .and_then(|file| file.sync_all())
            .map_err(|_| AdminError::Failed)?;
        // Same-directory hard link publishes the verified bytes without overwrite.
        fs::hard_link(&self.temporary, &self.destination).map_err(|_| AdminError::Destination)
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.temporary);
    }
}

fn sqlite_url(path: &Path) -> Result<String, AdminError> {
    let name = path.to_str().ok_or(AdminError::InvalidInput)?;
    if name.contains(['?', '#', '%']) {
        return Err(AdminError::InvalidInput);
    }
    Ok(format!("sqlite:///{}", name.replace('\\', "/")))
}

async fn check_sqlite(path: &Path) -> Result<(), AdminError> {
    let deadline = Instant::now() + SQL_BUDGET;
    let options = crate::sqlite_snapshot_options(&sqlite_url(path)?)?;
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
        crate::sqlite_snapshot_options(url)?;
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
async fn open_sqlite(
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

#[derive(Clone)]
struct PgSelection {
    host: String,
    port: String,
    user: String,
    password: String,
    name: String,
    sslmode: Option<String>,
}

fn decode(value: &str) -> Result<String, AdminError> {
    percent_encoding::percent_decode_str(value)
        .decode_utf8()
        .map(|text| text.into_owned())
        .map_err(|_| AdminError::InvalidInput)
}

impl PgSelection {
    fn parse(url: &str) -> Result<Self, AdminError> {
        let normalized;
        let url = if let Some(rest) = url.strip_prefix("postgresql+psycopg://") {
            normalized = format!("postgresql://{rest}");
            &normalized
        } else {
            url
        };
        let url = Url::parse(url).map_err(|_| AdminError::InvalidInput)?;
        if !matches!(url.scheme(), "postgres" | "postgresql") || url.fragment().is_some() {
            return Err(AdminError::InvalidInput);
        }
        let host = url
            .host_str()
            .ok_or(AdminError::InvalidInput)?
            .trim_matches(['[', ']']);
        let name = url
            .path()
            .strip_prefix('/')
            .ok_or(AdminError::InvalidInput)?;
        let mut sslmode = None;
        for (setting, value) in url.query_pairs() {
            if setting != "sslmode"
                || sslmode.is_some()
                || !matches!(
                    value.as_ref(),
                    "disable" | "prefer" | "require" | "verify-ca" | "verify-full"
                )
            {
                return Err(AdminError::InvalidInput);
            }
            sslmode = Some(value.into_owned());
        }
        let user = decode(url.username())?;
        let password = decode(url.password().unwrap_or_default())?;
        let name = decode(name)?;
        if user.is_empty() || !valid_schema_database_name(&name) {
            return Err(AdminError::InvalidInput);
        }
        Ok(Self {
            host: host.to_owned(),
            port: url.port().unwrap_or(5432).to_string(),
            user,
            password,
            name,
            sslmode,
        })
    }

    fn tool(&self, binary: &Path, expected: &str) -> Result<Command, AdminError> {
        let executable = binary.file_name().and_then(|stem| stem.to_str());
        if !binary.is_absolute()
            || !binary.is_file()
            || !executable.is_some_and(|name| {
                name.eq_ignore_ascii_case(expected)
                    || name
                        .strip_suffix(".exe")
                        .is_some_and(|stem| stem.eq_ignore_ascii_case(expected))
            })
        {
            return Err(AdminError::InvalidInput);
        }
        let mut command = Command::new(binary);
        command
            .env_clear()
            .kill_on_drop(true)
            .env("PGHOST", &self.host)
            .env("PGPORT", &self.port)
            .env("PGUSER", &self.user)
            .env("PGPASSWORD", &self.password)
            .env("PGDATABASE", &self.name)
            .env("PGCONNECT_TIMEOUT", "5")
            .env("PGCLIENTENCODING", "UTF8")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(sslmode) = &self.sslmode {
            command.env("PGSSLMODE", sslmode);
        }
        #[cfg(windows)]
        if let Some(root) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", root);
        }
        Ok(command)
    }
}

fn valid_schema_database_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 63
        && name.as_bytes()[0].is_ascii_lowercase()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

/// Create a new database with the connected role as its owner.
/// The caller supplies the PostgreSQL administrative connection explicitly.
pub async fn provision_postgres(admin: &str, name: &str) -> Result<(), AdminError> {
    if !valid_schema_database_name(name) || matches!(name, "postgres" | "template0" | "template1") {
        return Err(AdminError::InvalidInput);
    }
    let options = postgres_options(admin)?;
    timeout(SQL_BUDGET, async {
        let mut connection = PgConnection::connect_with(&options)
            .await
            .map_err(|_| AdminError::Failed)?;
        connection
            .execute(format!(r#"CREATE DATABASE "{name}" TEMPLATE template0"#).as_str())
            .await
            .map_err(|_| AdminError::Failed)?;
        Ok(())
    })
    .await
    .map_err(|_| AdminError::TimedOut)?
}

async fn run(command: &mut Command) -> Result<(), AdminError> {
    let mut child = command.spawn().map_err(|_| AdminError::Failed)?;
    match timeout(TRANSFER_BUDGET, child.wait()).await {
        Ok(Ok(status)) if status.success() => Ok(()),
        Ok(_) => Err(AdminError::Failed),
        Err(_) => {
            let _ = timeout(Duration::from_secs(5), child.kill()).await;
            Err(AdminError::TimedOut)
        }
    }
}

/// Write a PostgreSQL custom-format backup with the selected pg_dump.
pub async fn backup_postgres(
    url: &str,
    destination: &Path,
    pg_dump: &Path,
) -> Result<(), AdminError> {
    let selection = PgSelection::parse(url)?;
    let output = Output::new(destination)?;
    let mut command = selection.tool(pg_dump, "pg_dump")?;
    command
        .args([
            "--no-password",
            "--format=custom",
            "--no-owner",
            "--no-privileges",
            "--file",
        ])
        .arg(&output.temporary);
    run(&mut command).await?;
    if fs::metadata(&output.temporary)
        .map_err(|_| AdminError::Failed)?
        .len()
        == 0
    {
        return Err(AdminError::Integrity);
    }
    output.publish()
}

/// Restore to a newly provisioned database, with no destructive overwrite.
/// An unsuccessful restore leaves the new, normally empty database for review.
pub async fn restore_postgres(
    admin: &str,
    name: &str,
    backup: &Path,
    pg_restore: &Path,
) -> Result<(), AdminError> {
    if !backup.is_absolute() || !backup.symlink_metadata().is_ok_and(|item| item.is_file()) {
        return Err(AdminError::InvalidInput);
    }
    let mut selection = PgSelection::parse(admin)?;
    selection.name = name.to_owned();
    let mut command = selection.tool(pg_restore, "pg_restore")?;
    provision_postgres(admin, name).await?;
    command
        .args([
            "--no-password",
            "--exit-on-error",
            "--single-transaction",
            "--no-owner",
            "--no-privileges",
            "--dbname",
            name,
            "--",
        ])
        .arg(backup);
    run(&mut command).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn long_sqlite_work_is_interrupted_inside_the_database() {
        let options = sqlx::sqlite::SqliteConnectOptions::new().in_memory(true);
        let deadline = Instant::now() + Duration::from_secs(1);
        let mut connection = open_sqlite(options, deadline).await.unwrap();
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
