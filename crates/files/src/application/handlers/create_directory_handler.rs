use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::create_directory_command::CreateDirectoryCommand;
use crate::application::mappers::entry_view::EntryView;
use crate::application::ports::file_operations::FileOperations;
use crate::application::services::path_guard::PathGuard;
use crate::domain::types::entry_kind::EntryKind;
use crate::domain::types::files_error::FilesError;

/// Creates a folder in a folder of the tree; never replaces an existing entry.
///
/// Blocking (touches the filesystem): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct CreateDirectoryHandler {
    guard: Arc<PathGuard>,
    operations: Arc<dyn FileOperations>,
    changes: Arc<Mutex<()>>,
}

impl CreateDirectoryHandler {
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

    pub fn handle(&self, command: CreateDirectoryCommand) -> Result<EntryView, FilesError> {
        let root = self.guard.root(&command.root)?;
        let _changing = self.changes.lock_unpoisoned();
        let path = self
            .guard
            .new_entry(&root, &command.parent, &command.name)?;
        self.operations.create_directory(&path)?;
        tracing::debug!(path = %path.display(), "created");
        Ok(EntryView::new(&path, EntryKind::Directory))
    }
}
