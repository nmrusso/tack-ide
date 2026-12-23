use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::let_go_root_command::LetGoRootCommand;
use crate::application::ports::file_watcher::FileWatcher;
use crate::domain::model::file_root::FileRoot;
use crate::domain::model::watched_roots::WatchedRoots;
use crate::domain::types::files_error::FilesError;

/// Ends one `HoldRoot`; the root's watcher stops when neither the page nor another module follows
/// it any more. The folder may be gone from disk by now.
#[derive(Clone)]
pub struct LetGoRootHandler {
    watcher: Arc<dyn FileWatcher>,
    watched: Arc<Mutex<WatchedRoots>>,
}

impl LetGoRootHandler {
    pub(crate) fn new(watcher: Arc<dyn FileWatcher>, watched: Arc<Mutex<WatchedRoots>>) -> Self {
        Self { watcher, watched }
    }

    pub fn handle(&self, command: LetGoRootCommand) -> Result<(), FilesError> {
        let root = FileRoot::new(command.root)?;
        let mut watched = self.watched.lock_unpoisoned();
        if watched.let_go(&root) {
            self.watcher.unwatch(&root);
            tracing::info!(root = %root.as_path().display(), "stopped watching");
        }
        Ok(())
    }
}
