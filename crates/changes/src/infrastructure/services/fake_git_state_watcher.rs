//! A `GitStateWatcher` that watches nothing on disk, for the tests of this module and of the
//! modules that use its contract (feature `test-support`, never in the app).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::ports::git_state_listener::GitStateListener;
use crate::application::ports::git_state_watcher::GitStateWatcher;
use crate::domain::types::changes_error::ChangesError;
use crate::domain::types::git_location::GitLocation;
use crate::domain::types::refresh_reason::RefreshReason;

/// A watched worktree and who is told about its changes.
type Watch = (GitLocation, Arc<dyn GitStateListener>);

/// Remembers what it was asked to follow, with the listener, so a test can report a change of
/// git state itself (`fire`). Every `watch` call is kept, so a test sees a root watched twice;
/// the latest one of a root is the one that reports.
#[derive(Default)]
pub struct FakeGitStateWatcher {
    watched: Mutex<Vec<Watch>>,
    unwatched: Mutex<Vec<PathBuf>>,
    /// Working-tree changes reported, per worktree root, in order.
    working_tree: Mutex<Vec<PathBuf>>,
}

impl FakeGitStateWatcher {
    /// The roots watched now, in the order they started (a root watched twice, twice).
    pub fn roots(&self) -> Vec<PathBuf> {
        self.watched
            .lock_unpoisoned()
            .iter()
            .map(|(location, _)| location.root.clone())
            .collect()
    }

    /// The listener the watch of `root` reports to.
    #[expect(clippy::expect_used, reason = "a test fake fails the test loudly")]
    pub fn listener(&self, root: &str) -> Watch {
        self.watched
            .lock_unpoisoned()
            .iter()
            .rev()
            .find(|(location, _)| location.root == Path::new(root))
            .cloned()
            .expect("the worktree is watched")
    }

    /// The git state of the watched worktree at `root` changed for `reasons`.
    pub fn fire(&self, root: &str, reasons: &[RefreshReason]) {
        let (location, listener) = self.listener(root);
        listener.git_state_changed(&location, reasons);
    }

    /// The roots unwatched, in order.
    pub fn unwatched(&self) -> Vec<PathBuf> {
        self.unwatched.lock_unpoisoned().clone()
    }

    /// The roots whose working tree was reported changed, in order.
    pub fn working_tree_changes(&self) -> Vec<PathBuf> {
        self.working_tree.lock_unpoisoned().clone()
    }
}

impl GitStateWatcher for FakeGitStateWatcher {
    fn watch(
        &self,
        location: &GitLocation,
        listener: Arc<dyn GitStateListener>,
    ) -> Result<(), ChangesError> {
        self.watched
            .lock_unpoisoned()
            .push((location.clone(), listener));
        Ok(())
    }

    fn unwatch(&self, root: &Path) {
        self.watched
            .lock_unpoisoned()
            .retain(|(location, _)| location.root != root);
        self.unwatched.lock_unpoisoned().push(root.to_path_buf());
    }

    fn working_tree_changed(&self, root: &Path) {
        self.working_tree.lock_unpoisoned().push(root.to_path_buf());
    }
}
