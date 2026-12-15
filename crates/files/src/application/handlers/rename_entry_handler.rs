use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::rename_entry_command::RenameEntryCommand;
use crate::application::mappers::entry_view::EntryView;
use crate::application::ports::file_operations::FileOperations;
use crate::application::services::path_guard::PathGuard;
use crate::domain::model::entry_name::EntryName;
use crate::domain::types::files_error::FilesError;

/// Renames a file or folder in place (a symlink as a link). Never replaces an existing entry;
/// the same name is a no-op.
///
/// Blocking (touches the filesystem): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct RenameEntryHandler {
    guard: Arc<PathGuard>,
    operations: Arc<dyn FileOperations>,
    changes: Arc<Mutex<()>>,
}

impl RenameEntryHandler {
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

    pub fn handle(&self, command: RenameEntryCommand) -> Result<EntryView, FilesError> {
        let root = self.guard.root(&command.root)?;
        let name = EntryName::try_from(command.new_name.as_str())?;
        let _changing = self.changes.lock_unpoisoned();
        let entry = self.guard.entry(&root, &command.path)?;
        let renamed = entry.path.with_file_name(name.as_str());
        let renamed = if renamed == entry.path {
            renamed
        } else {
            let renamed = self.guard.vacant(renamed)?;
            self.operations.rename(&entry.path, &renamed)?;
            tracing::debug!(from = %entry.path.display(), to = %renamed.display(), "renamed");
            renamed
        };
        Ok(EntryView::new(&renamed, entry.metadata.kind))
    }
}
