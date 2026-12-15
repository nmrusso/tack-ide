use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::duplicate_entry_command::DuplicateEntryCommand;
use crate::application::mappers::entry_view::EntryView;
use crate::application::ports::file_operations::FileOperations;
use crate::application::ports::file_system::FileSystem;
use crate::application::services::path_guard::PathGuard;
use crate::domain::model::entry_name::EntryName;
use crate::domain::types::file_limits::MAX_DUPLICATE_ATTEMPTS;
use crate::domain::types::files_error::FilesError;

/// Copies a file or folder next to itself under the first free `copy` name (`a copy.txt`,
/// `a copy 2.txt`…). Symlinks inside are copied as links.
///
/// Blocking (copies on the filesystem): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct DuplicateEntryHandler {
    guard: Arc<PathGuard>,
    file_system: Arc<dyn FileSystem>,
    operations: Arc<dyn FileOperations>,
    changes: Arc<Mutex<()>>,
}

impl DuplicateEntryHandler {
    pub(crate) fn new(
        guard: Arc<PathGuard>,
        file_system: Arc<dyn FileSystem>,
        operations: Arc<dyn FileOperations>,
        changes: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            guard,
            file_system,
            operations,
            changes,
        }
    }

    pub fn handle(&self, command: DuplicateEntryCommand) -> Result<EntryView, FilesError> {
        let root = self.guard.root(&command.root)?;
        let _changing = self.changes.lock_unpoisoned();
        let entry = self.guard.entry(&root, &command.path)?;
        let name = entry
            .path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .ok_or_else(|| FilesError::NotFound(command.path.clone()))?;
        let name = EntryName::try_from(name.as_str())?;
        let is_directory = entry.metadata.is_directory();
        for attempt in 1..=MAX_DUPLICATE_ATTEMPTS {
            let copy = entry
                .path
                .with_file_name(name.copy_name(attempt, is_directory).as_str());
            if self.file_system.entry_metadata(&copy)?.is_none() {
                self.operations.copy(&entry.path, &copy)?;
                tracing::debug!(from = %entry.path.display(), to = %copy.display(), "duplicated");
                return Ok(EntryView::new(&copy, entry.metadata.kind));
            }
        }
        Err(FilesError::AlreadyExists(format!(
            "{} (every copy name up to {MAX_DUPLICATE_ATTEMPTS})",
            command.path
        )))
    }
}
