use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

use uuid::Uuid;

use super::AdminError;

pub(super) struct Output {
    pub(super) temporary: PathBuf,
    destination: PathBuf,
}

impl Output {
    pub(super) fn new(destination: &Path) -> Result<Self, AdminError> {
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

    pub(super) fn publish(self) -> Result<(), AdminError> {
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
