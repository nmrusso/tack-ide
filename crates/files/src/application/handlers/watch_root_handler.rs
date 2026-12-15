use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::watch_root_command::WatchRootCommand;
use crate::application::ports::file_watcher::FileWatcher;
use crate::application::services::path_guard::PathGuard;
use crate::domain::model::watched_roots::WatchedRoots;
use crate::domain::types::files_error::FilesError;

/// Starts reporting changes under a root (`FilesChanged`, debounced). Watching a root already
/// watched only counts one more watcher. Returns the canonical root the events carry.
///
/// Blocking (the watcher walks the tree to install itself): async entry points run it on a
/// blocking thread.
#[derive(Clone)]
pub struct WatchRootHandler {
    guard: Arc<PathGuard>,
    watcher: Arc<dyn FileWatcher>,
    watched: Arc<Mutex<WatchedRoots>>,
}

impl WatchRootHandler {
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

    pub fn handle(&self, command: WatchRootCommand) -> Result<String, FilesError> {
        let root = self.guard.root(&command.root)?;
        let mut watched = self.watched.lock_unpoisoned();
        if watched.acquire(&root) {
            if let Err(error) = self.watcher.watch(&root) {
                watched.release(&root);
                return Err(error);
            }
            tracing::info!(root = %root.as_path().display(), "watching");
        }
        Ok(root.as_path().display().to_string())
    }
}
