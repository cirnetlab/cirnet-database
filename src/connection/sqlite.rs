use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use sqlx::ConnectOptions;
use sqlx::sqlite::SqliteConnectOptions;

use crate::DbError;

pub(crate) fn sqlite_options(url: &str) -> Result<SqliteConnectOptions, DbError> {
    let normalized;
    let url = if let Some(filename) = url.strip_prefix("sqlite:///") {
        normalized = format!("sqlite://{filename}");
        &normalized
    } else {
        url
    };
    url.parse().map_err(|_| DbError::InvalidUrl)
}

pub(crate) fn sqlite_snapshot_options(url: &str) -> Result<SqliteConnectOptions, DbError> {
    // SQLAlchemy's third slash separates the driver from the filename.
    // SQLx uses two slashes and treats the remaining path verbatim.
    closed_sqlite_snapshot(sqlite_options(url)?)
}

pub(crate) fn closed_sqlite_snapshot(
    options: SqliteConnectOptions,
) -> Result<SqliteConnectOptions, DbError> {
    let path = fs::canonicalize(options.get_filename()).map_err(|_| DbError::Unavailable)?;
    if !path.is_file() {
        return Err(DbError::Unavailable);
    }

    let wal = sidecar(&path, "-wal");
    if sidecar_size(&wal)? != 0 {
        return Err(DbError::UnsafeSnapshot);
    }
    let journal = sidecar(&path, "-journal");
    if sidecar_size(&journal)? != 0 {
        let mut header = [0u8; 8];
        File::open(journal)
            .and_then(|mut file| file.read_exact(&mut header))
            .map_err(|_| DbError::UnsafeSnapshot)?;
        // SQLite PERSIST mode can retain a journal whose header was zeroed
        // at commit. A nonzero header requires recovery before copying.
        if header != [0; 8] {
            return Err(DbError::UnsafeSnapshot);
        }
    }
    Ok(options
        .read_only(true)
        .create_if_missing(false)
        .in_memory(false)
        .immutable(true)
        .pragma("query_only", "ON")
        .disable_statement_logging())
}

fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    name.into()
}

fn sidecar_size(path: &Path) -> Result<u64, DbError> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => Ok(metadata.len()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(0),
        _ => Err(DbError::UnsafeSnapshot),
    }
}

pub(crate) fn sqlite_write_options(
    url: &str,
    allow_create: bool,
) -> Result<SqliteConnectOptions, DbError> {
    if let Some((_, parameters)) = url.split_once('?') {
        let incompatible =
            url::form_urlencoded::parse(parameters.as_bytes()).any(|(key, value)| {
                matches!(
                    (key.as_ref(), value.as_ref()),
                    ("mode", "ro" | "memory") | ("immutable", "true" | "1")
                )
            });
        if incompatible {
            return Err(DbError::InvalidUrl);
        }
    }
    let options = sqlite_options(url)?;
    let filename = options.get_filename();
    if filename.as_os_str().is_empty()
        || filename
            .to_string_lossy()
            .starts_with("file:sqlx-in-memory-")
    {
        return Err(DbError::InvalidUrl);
    }
    if !allow_create && !filename.is_file() {
        return Err(DbError::Unavailable);
    }
    Ok(options
        .create_if_missing(allow_create)
        .foreign_keys(true)
        .disable_statement_logging())
}
