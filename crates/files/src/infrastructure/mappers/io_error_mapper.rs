//! Maps `std::io` failures and times to the module's types: an I/O failure on a path becomes a
//! `FilesError` (`From<PathIoError>`), a file time becomes epoch milliseconds (`millis`).

use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::types::files_error::FilesError;

/// An `std::io` failure and the path it happened on.
pub(crate) struct PathIoError<'a> {
    path: &'a Path,
    error: io::Error,
}

impl<'a> PathIoError<'a> {
    pub(crate) const fn new(path: &'a Path, error: io::Error) -> Self {
        Self { path, error }
    }
}

impl From<PathIoError<'_>> for FilesError {
    fn from(failure: PathIoError<'_>) -> Self {
        let shown = failure.path.display().to_string();
        match failure.error.kind() {
            io::ErrorKind::NotFound => Self::NotFound(shown),
            io::ErrorKind::AlreadyExists | io::ErrorKind::DirectoryNotEmpty => {
                Self::AlreadyExists(shown)
            }
            io::ErrorKind::NotADirectory => Self::NotADirectory(shown),
            io::ErrorKind::IsADirectory => Self::NotAFile(shown),
            _ => Self::Io {
                path: shown,
                reason: failure.error.to_string(),
            },
        }
    }
}

/// Milliseconds since the Unix epoch (0 when unknown or before it).
pub(crate) fn millis(time: io::Result<SystemTime>) -> u64 {
    time.ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}
