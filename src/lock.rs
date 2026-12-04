//! Dedicated session and file locks for an exact database identity.
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::{postgres_options, sqlite_options};
use sqlx::Connection;
use sqlx::postgres::PgConnection;
use tokio::sync::Mutex;
use tokio::time::timeout;

/// The owning domain selects a stable lock key, file suffix and deadline.
#[derive(Clone, Copy)]
pub struct LockSpec {
    pub postgres_key: i64,
    pub sqlite_suffix: &'static str,
    pub deadline: Duration,
}

#[derive(Debug, thiserror::Error)]
pub enum LockError {
    #[error("Unsupported database lock URL")]
    InvalidUrl,
    #[error("The database lock is already held")]
    Busy,
    #[error("Unsafe database or lock file identity")]
    UnsafeIdentity,
    #[error("Database lock unavailable")]
    Unavailable,
    #[error("Database lock was lost")]
    Lost,
}

pub struct DatabaseLock {
    backend: Backend,
    lost: AtomicBool,
}

enum Backend {
    Postgres(PostgresAuthority),
    Sqlite(SqliteAuthority),
}

struct PostgresAuthority {
    connection: Mutex<PgConnection>,
    pid: i32,
    spec: LockSpec,
}

struct SqliteAuthority {
    database_path: PathBuf,
    lock_path: PathBuf,
    database_file: File,
    lock_file: File,
    database_identity: FileIdentity,
    lock_identity: FileIdentity,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FileIdentity {
    volume: u64,
    index: u64,
    links: u64,
}

impl DatabaseLock {
    /// Acquire the selected lock and verify it on the same session.
    pub async fn acquire(database_url: &str, spec: LockSpec) -> Result<Self, LockError> {
        if spec.deadline.is_zero()
            || !spec.sqlite_suffix.starts_with('.')
            || spec.sqlite_suffix.len() < 2
            || !spec.sqlite_suffix[1..]
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
        {
            return Err(LockError::InvalidUrl);
        }
        let backend = if database_url.starts_with("sqlite:") {
            Backend::Sqlite(SqliteAuthority::acquire(database_url, spec.sqlite_suffix)?)
        } else {
            Backend::Postgres(PostgresAuthority::acquire(database_url, spec).await?)
        };
        let authority = Self {
            backend,
            lost: AtomicBool::new(false),
        };
        authority.check().await?;
        Ok(authority)
    }

    /// Check the original lock. A failed proof is sticky and never opens a new session.
    pub async fn check(&self) -> Result<(), LockError> {
        if self.is_lost() {
            return Err(LockError::Lost);
        }
        let held = match &self.backend {
            Backend::Postgres(authority) => authority.held().await,
            Backend::Sqlite(authority) => authority.held(),
        };
        if !held {
            self.lost.store(true, Ordering::Release);
        }
        if self.is_lost() {
            Err(LockError::Lost)
        } else {
            Ok(())
        }
    }

    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Acquire)
    }
}

impl PostgresAuthority {
    async fn acquire(url: &str, spec: LockSpec) -> Result<Self, LockError> {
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

    async fn held(&self) -> bool {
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
                .bind(self.spec.postgres_key >> 32)
                .bind(self.spec.postgres_key & 0xffff_ffff)
                .fetch_one(&mut *connection)
                .await
            })
            .await,
            Ok(Ok(true))
        )
    }
}

impl SqliteAuthority {
    fn acquire(url: &str, suffix: &str) -> Result<Self, LockError> {
        let options = sqlite_options(url).map_err(|_| LockError::InvalidUrl)?;
        let database_path =
            fs::canonicalize(options.get_filename()).map_err(|_| LockError::Unavailable)?;
        let database_file = open_owned_file(&database_path, false, false)?;
        let database_identity = single_identity(&database_file)?;
        let mut lock_path = database_path.as_os_str().to_os_string();
        lock_path.push(suffix);
        let lock_path = PathBuf::from(lock_path);
        let lock_file = open_owned_file(&lock_path, true, true)?;
        let lock_identity = single_identity(&lock_file)?;
        match lock_file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(LockError::Busy),
            Err(TryLockError::Error(_)) => return Err(LockError::Unavailable),
        }
        Ok(Self {
            database_path,
            lock_path,
            database_file,
            lock_file,
            database_identity,
            lock_identity,
        })
    }

    fn held(&self) -> bool {
        matches!(single_identity(&self.database_file), Ok(id) if id == self.database_identity)
            && matches!(single_identity(&self.lock_file), Ok(id) if id == self.lock_identity)
            && same_identity(&self.database_path, self.database_identity)
            && same_identity(&self.lock_path, self.lock_identity)
    }
}

fn open_owned_file(path: &Path, write: bool, create: bool) -> Result<File, LockError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if !metadata.is_file() => return Err(LockError::UnsafeIdentity),
        Err(error) if !create || error.kind() != io::ErrorKind::NotFound => {
            return Err(LockError::Unavailable);
        }
        _ => {}
    }
    let mut options = OpenOptions::new();
    options
        .read(true)
        .write(write)
        .create(create)
        .truncate(false);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE};
        // Keep writers functional while forbidding rename or replacement
        // of the open database and lock files until this guard drops.
        options.share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path).map_err(|_| LockError::Unavailable)
}

fn single_identity(file: &File) -> Result<FileIdentity, LockError> {
    let identity = file_identity(file).map_err(|_| LockError::Unavailable)?;
    if identity.links != 1 {
        return Err(LockError::UnsafeIdentity);
    }
    Ok(identity)
}

fn same_identity(path: &Path, expected: FileIdentity) -> bool {
    open_owned_file(path, false, false)
        .and_then(|file| single_identity(&file))
        .is_ok_and(|identity| identity == expected)
}

#[cfg(unix)]
fn file_identity(file: &File) -> io::Result<FileIdentity> {
    use std::os::unix::fs::MetadataExt;
    let metadata = file.metadata()?;
    Ok(FileIdentity {
        volume: metadata.dev(),
        index: metadata.ino(),
        links: metadata.nlink(),
    })
}

#[cfg(windows)]
fn file_identity(file: &File) -> io::Result<FileIdentity> {
    use std::mem::MaybeUninit;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };
    let mut information = MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    // The File owns a valid handle for the duration of the Win32 call, and
    // the output points to writable storage of the required size and layout.
    let success =
        unsafe { GetFileInformationByHandle(file.as_raw_handle(), information.as_mut_ptr()) };
    if success == 0 {
        return Err(io::Error::last_os_error());
    }
    // The Win32 API initialized the record on success.
    let information = unsafe { information.assume_init() };
    Ok(FileIdentity {
        volume: u64::from(information.dwVolumeSerialNumber),
        index: (u64::from(information.nFileIndexHigh) << 32) | u64::from(information.nFileIndexLow),
        links: u64::from(information.nNumberOfLinks),
    })
}

#[cfg(not(any(unix, windows)))]
fn file_identity(_: &File) -> io::Result<FileIdentity> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "File identity unavailable",
    ))
}
