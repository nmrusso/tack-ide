use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::move_entry_command::MoveEntryCommand;
use crate::application::mappers::entry_view::EntryView;
use crate::application::ports::file_operations::FileOperations;
use crate::application::services::path_guard::PathGuard;
use crate::domain::types::files_error::FilesError;

/// Moves a file or folder into another folder of the tree (drag & drop). A folder cannot go
/// inside itself; an existing entry is never replaced; its own folder is a no-op.
///
/// Blocking (touches the filesystem): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct MoveEntryHandler {
    guard: Arc<PathGuard>,
    operations: Arc<dyn FileOperations>,
    changes: Arc<Mutex<()>>,
}

impl MoveEntryHandler {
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

    pub fn handle(&self, command: MoveEntryCommand) -> Result<EntryView, FilesError> {
        let root = self.guard.root(&command.root)?;
        let _changing = self.changes.lock_unpoisoned();
        let entry = self.guard.entry(&root, &command.path)?;
        let target = self.guard.existing_directory(&root, &command.target_dir)?;
        if target.starts_with(&entry.path) {
            return Err(FilesError::MoveIntoItself {
                from: command.path,
                into: command.target_dir,
            });
        }
        let name = entry
            .path
            .file_name()
            .ok_or_else(|| FilesError::NotFound(command.path.clone()))?;
        let moved = target.join(name);
        let moved = if moved == entry.path {
            moved
        } else {
            let moved = self.guard.vacant(moved)?;
            self.operations.rename(&entry.path, &moved)?;
            tracing::debug!(from = %entry.path.display(), to = %moved.display(), "moved");
            moved
        };
        Ok(EntryView::new(&moved, entry.metadata.kind))
    }
}
