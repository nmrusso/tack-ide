use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::write_file_command::WriteFileCommand;
use crate::application::mappers::file_version_view::FileVersionView;
use crate::application::ports::file_system::FileSystem;
use crate::application::services::path_guard::PathGuard;
use crate::domain::model::file_version::FileVersion;
use crate::domain::types::file_limits::MAX_TEXT_FILE_BYTES;
use crate::domain::types::files_error::FilesError;

/// Saves a file the editor opened. The file on disk is read first and the save is refused with
/// `FileChangedSinceRead` if its content is no longer the version the editor read: what an agent
/// wrote is never silently overwritten. Only an explicit `overwrite` skips the check. Returns
/// the version just written.
///
/// Blocking (touches the filesystem): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct WriteFileHandler {
    guard: Arc<PathGuard>,
    file_system: Arc<dyn FileSystem>,
    /// Held from the version check to the write, and by every other change of the tree.
    changes: Arc<Mutex<()>>,
}

impl WriteFileHandler {
    pub(crate) fn new(
        guard: Arc<PathGuard>,
        file_system: Arc<dyn FileSystem>,
        changes: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            guard,
            file_system,
            changes,
        }
    }

    pub fn handle(&self, command: WriteFileCommand) -> Result<FileVersionView, FilesError> {
        let root = self.guard.root(&command.root)?;
        let file = self.guard.existing_file(&root, &command.path)?;
        let _changing = self.changes.lock_unpoisoned();
        if !command.overwrite {
            // A larger one is no longer what the editor read, whatever the rest of it is.
            let current = self.file_system.read(&file.path, MAX_TEXT_FILE_BYTES)?;
            let on_disk = FileVersion::of(&current.bytes, current.modified_ms);
            if !on_disk.has_content_hash(&command.expected_hash) {
                return Err(FilesError::FileChangedSinceRead(command.path));
            }
        }
        let bytes = command.content.as_bytes();
        let modified_ms = self.file_system.write(&file.path, bytes)?;
        tracing::debug!(path = %file.path.display(), "file saved");
        Ok((&FileVersion::of(bytes, modified_ms)).into())
    }
}
