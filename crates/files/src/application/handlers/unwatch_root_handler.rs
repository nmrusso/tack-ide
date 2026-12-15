use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::unwatch_root_command::UnwatchRootCommand;
use crate::application::ports::file_watcher::FileWatcher;
use crate::application::services::path_guard::PathGuard;
use crate::application::validations::absolute_root_path::absolute_root_path;
use crate::domain::model::file_root::FileRoot;
use crate::domain::model::watched_roots::WatchedRoots;
use crate::domain::types::files_error::FilesError;

/// One watcher of a root less; the watcher stops with the last one. A root that disappeared
/// from disk is matched as given.
#[derive(Clone)]
pub struct UnwatchRootHandler {
    guard: Arc<PathGuard>,
    watcher: Arc<dyn FileWatcher>,
    watched: Arc<Mutex<WatchedRoots>>,
}

impl UnwatchRootHandler {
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

    pub fn handle(&self, command: UnwatchRootCommand) -> Result<(), FilesError> {
        let root = match self.guard.existing_root(&command.root) {
            Ok(root) => root,
            Err(_) => FileRoot::new(absolute_root_path(&command.root)?)?,
        };
        let mut watched = self.watched.lock_unpoisoned();
        if watched.release(&root) {
            self.watcher.unwatch(&root);
            tracing::info!(root = %root.as_path().display(), "stopped watching");
        }
        Ok(())
    }
}
