use std::sync::Arc;

use crate::application::commands::reveal_in_system_command::RevealInSystemCommand;
use crate::application::ports::system_revealer::SystemRevealer;
use crate::application::services::path_guard::PathGuard;
use crate::domain::types::files_error::FilesError;

/// Shows an entry of the tree (or the root itself) in the desktop file manager.
///
/// Blocking (starts a process): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct RevealInSystemHandler {
    guard: Arc<PathGuard>,
    revealer: Arc<dyn SystemRevealer>,
}

impl RevealInSystemHandler {
    pub(crate) fn new(guard: Arc<PathGuard>, revealer: Arc<dyn SystemRevealer>) -> Self {
        Self { guard, revealer }
    }

    pub fn handle(&self, command: RevealInSystemCommand) -> Result<(), FilesError> {
        let root = self.guard.root(&command.root)?;
        let path = match self.guard.entry(&root, &command.path) {
            Ok(entry) => entry.path,
            Err(FilesError::RootNotModifiable(_)) => root.as_path().to_path_buf(),
            Err(error) => return Err(error),
        };
        self.revealer.reveal(&path)
    }
}
