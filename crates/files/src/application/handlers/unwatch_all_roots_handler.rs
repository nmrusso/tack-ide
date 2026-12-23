use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::unwatch_all_roots_command::UnwatchAllRootsCommand;
use crate::application::ports::file_watcher::FileWatcher;
use crate::domain::model::watched_roots::WatchedRoots;

/// Ends every watch of the page at once (it reloaded, or the app is exiting); returns how many
/// roots are not watched any more. A root another module holds stays watched for it.
#[derive(Clone)]
pub struct UnwatchAllRootsHandler {
    watcher: Arc<dyn FileWatcher>,
    watched: Arc<Mutex<WatchedRoots>>,
}

impl UnwatchAllRootsHandler {
    pub(crate) fn new(watcher: Arc<dyn FileWatcher>, watched: Arc<Mutex<WatchedRoots>>) -> Self {
        Self { watcher, watched }
    }

    pub fn handle(&self, _command: UnwatchAllRootsCommand) -> usize {
        let mut watched = self.watched.lock_unpoisoned();
        let roots = watched.release_all();
        for root in &roots {
            self.watcher.unwatch(root);
        }
        if !roots.is_empty() {
            tracing::info!(roots = roots.len(), "stopped watching the page's roots");
        }
        roots.len()
    }
}
