use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

use super::LockError;
use crate::connection::sqlite_options;

pub(super) struct SqliteAuthority {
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

impl SqliteAuthority {
    pub(super) fn acquire(url: &str, suffix: &str) -> Result<Self, LockError> {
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

    pub(super) fn held(&self) -> bool {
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
