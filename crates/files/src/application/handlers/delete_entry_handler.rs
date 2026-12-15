use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::delete_entry_command::DeleteEntryCommand;
use crate::application::ports::file_operations::FileOperations;
use crate::application::services::path_guard::PathGuard;
use crate::domain::types::files_error::FilesError;

/// Moves a file or folder to the system trash (a symlink as a link, never its target). Never
/// deletes for good; the root itself cannot be deleted. The UI confirms folders first.
///
/// Blocking (touches the filesystem): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct DeleteEntryHandler {
    guard: Arc<PathGuard>,
    operations: Arc<dyn FileOperations>,
    changes: Arc<Mutex<()>>,
}

impl DeleteEntryHandler {
    pub(crate) fn new(
        guard: Arc<PathGuard>,
        operations: Arc<dyn FileOperations>,
        changes: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            guard,
            operations,
            changes,
        }
    }

    pub fn handle(&self, command: DeleteEntryCommand) -> Result<(), FilesError> {
        let root = self.guard.root(&command.root)?;
        let _changing = self.changes.lock_unpoisoned();
        let entry = self.guard.entry(&root, &command.path)?;
        self.operations.trash(&entry.path)?;
        tracing::info!(path = %entry.path.display(), "moved to the trash");
        Ok(())
    }
}
