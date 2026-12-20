use std::fs::{self, OpenOptions};
use std::io::{self, Write};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::Mutex;

use shared::MutexExt;

use crate::domain::services::hook_settings_file::HookSettingsFile;
use crate::domain::types::provider_error::ProviderError;

/// `HookSettingsFile` on the local disk: the folder is created when missing, the file written
/// beside it under a temporary name (mode `0600` on Unix; on Windows it inherits the access list
/// of the user's data folder) and moved over the old one, so a Claude reading it never sees half
/// of it. One write at a time.
#[derive(Default)]
pub(crate) struct PrivateHookSettingsFile {
    writing: Mutex<()>,
}

impl HookSettingsFile for PrivateHookSettingsFile {
    fn write(&self, file: &Path, settings: &str) -> Result<(), ProviderError> {
        let _writing = self.writing.lock_unpoisoned();
        if fs::read(file).is_ok_and(|held| held == settings.as_bytes()) {
            return Ok(());
        }
        replace(file, settings).map_err(|error| {
            tracing::warn!(%error, file = %file.display(), "cannot write the hook settings");
            ProviderError::HookSettings(file.display().to_string())
        })
    }
}

fn replace(file: &Path, settings: &str) -> io::Result<()> {
    let folder = file.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(folder)?;
    let name = file.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let mut temporary_name = name.to_os_string();
    temporary_name.push(".writing");
    let temporary = folder.join(temporary_name);
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    options.mode(0o600);
    let written = options
        .open(&temporary)
        .and_then(|mut opened| opened.write_all(settings.as_bytes()))
        .and_then(|()| fs::rename(&temporary, file));
    if written.is_err() {
        fs::remove_file(&temporary).ok();
    }
    written
}
