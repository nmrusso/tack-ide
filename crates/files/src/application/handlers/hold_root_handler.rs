use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::hold_root_command::HoldRootCommand;
use crate::application::ports::file_watcher::FileWatcher;
use crate::application::services::path_guard::PathGuard;
use crate::domain::model::watched_roots::WatchedRoots;
use crate::domain::types::files_error::FilesError;

/// Follows a root for another module (`FilesChanged` on the module's bus), on the same watch as
/// the page's when it watches it too; a page that reloads does not end it. Returns the canonical
/// root the events carry.
///
/// Blocking (the watcher walks the tree to install itself).
#[derive(Clone)]
pub struct HoldRootHandler {
    guard: Arc<PathGuard>,
    watcher: Arc<dyn FileWatcher>,
    watched: Arc<Mutex<WatchedRoots>>,
}

impl HoldRootHandler {
    pub(crate) fn new(
        guard: Arc<PathGuard>,
        watcher: Arc<dyn FileWatcher>,
        watched: Arc<Mutex<WatchedRoots>>,
    ) -> Self {
        Self {
            guard,
            watcher,
            watched,
        }
    }

    pub fn handle(&self, command: &HoldRootCommand) -> Result<PathBuf, FilesError> {
        let root = self.guard.root(&command.root.display().to_string())?;
        let mut watched = self.watched.lock_unpoisoned();
        if watched.hold(&root) {
            if let Err(error) = self.watcher.watch(&root) {
                watched.let_go(&root);
                return Err(error);
            }
            tracing::info!(root = %root.as_path().display(), "watching for another module");
        }
        Ok(root.as_path().to_path_buf())
    }
}
