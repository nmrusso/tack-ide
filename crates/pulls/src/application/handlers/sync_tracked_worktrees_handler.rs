use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use changes::{GitLocation, GitStateWatcher};
use shared::MutexExt;

use crate::application::commands::sync_tracked_worktrees_command::SyncTrackedWorktreesCommand;
use crate::application::ports::work_locations::WorkLocations;
use crate::application::services::folder_locations::FolderLocations;
use crate::application::services::git_change_marker::GitChangeMarker;
use crate::application::services::tracked_pull_requests::TrackedPullRequests;
use crate::application::services::worktree_branches::WorktreeBranches;
use crate::domain::types::work_state::WorkState;

/// Tracks the worktrees sessions and listed subagents work in, or worked in until they ended: a
/// new one has its branch (and its repository's default branch, never asked about) read and its
/// branch becomes due; while someone works there its git state (refs, `HEAD`) is watched; one
/// nobody is listed for any more is dropped. One sync at a time. Blocking (git, only for folders
/// not seen before).
#[derive(Clone)]
pub struct SyncTrackedWorktreesHandler {
    locations: Arc<dyn WorkLocations>,
    branches: WorktreeBranches,
    folders: Arc<FolderLocations>,
    watcher: Arc<dyn GitStateWatcher>,
    marker: GitChangeMarker,
    tracked: TrackedPullRequests,
    one_at_a_time: Arc<Mutex<()>>,
}

impl SyncTrackedWorktreesHandler {
    pub(crate) fn new(
        locations: Arc<dyn WorkLocations>,
        branches: WorktreeBranches,
        watcher: Arc<dyn GitStateWatcher>,
        tracked: TrackedPullRequests,
    ) -> Self {
        Self {
            locations,
            branches,
            folders: Arc::new(FolderLocations::default()),
            watcher,
            marker: GitChangeMarker::new(tracked.clone()),
            tracked,
            one_at_a_time: Arc::new(Mutex::new(())),
        }
    }

    pub fn handle(&self, _command: SyncTrackedWorktreesCommand) {
        let _sync = self.one_at_a_time.lock_unpoisoned();
        let worktrees = self.worktrees();
        let tracked: BTreeSet<PathBuf> = self
            .tracked
            .update(|tracker, _| tracker.tracked_roots())
            .into_iter()
            .collect();

        for root in tracked.iter().filter(|root| !worktrees.contains_key(*root)) {
            self.tracked.update(|tracker, _| tracker.untrack(root));
            self.watcher.unwatch(root);
            tracing::info!(root = %root.display(), "pull request no longer tracked for a worktree");
        }
        for (root, (location, work)) in &worktrees {
            if tracked.contains(root) {
                self.follow_work(location, *work);
            } else {
                self.track(location, *work);
            }
        }
    }

    /// The worktrees work happens in, by root: active while anyone works there.
    fn worktrees(&self) -> BTreeMap<PathBuf, (GitLocation, WorkState)> {
        let mut folders: BTreeMap<PathBuf, WorkState> = BTreeMap::new();
        for location in self.locations.locations() {
            let state = folders.entry(location.folder).or_insert(location.state);
            *state = state.or(location.state);
        }
        let located = self.folders.worktrees_of(
            &folders.keys().cloned().collect(),
            &self.branches,
            self.tracked.now(),
        );
        let mut worktrees: BTreeMap<PathBuf, (GitLocation, WorkState)> = BTreeMap::new();
        for (folder, location) in located {
            let Some(state) = folders.get(&folder).copied() else {
                continue;
            };
            let (_, work) = worktrees
                .entry(location.root.clone())
                .or_insert((location, state));
            *work = work.or(state);
        }
        worktrees
    }

    fn track(&self, location: &GitLocation, work: WorkState) {
        let root = &location.root;
        let branch = self.branches.branch(root).unwrap_or_else(|error| {
            tracing::debug!(%error, root = %root.display(), "worktree branch not read");
            None
        });
        let default_branch = self.branches.default_branch(root).unwrap_or_else(|error| {
            tracing::debug!(%error, root = %root.display(), "default branch not read");
            None
        });
        self.tracked.update(|tracker, now| {
            tracker.track(
                root,
                &location.repository,
                branch.clone(),
                default_branch,
                work,
                now,
            );
        });
        if work.is_active() {
            self.watch(location);
        }
        tracing::info!(root = %root.display(), branch = ?branch, "pull request tracked for a worktree");
    }

    /// Only a worktree someone works in is watched: each watch takes a thread and an inotify
    /// instance, and ended subagents pile up.
    fn follow_work(&self, location: &GitLocation, work: WorkState) {
        let is_news = self
            .tracked
            .update(|tracker, now| tracker.work_is(&location.root, work, now));
        if !is_news {
            return;
        }
        if work.is_active() {
            self.watch(location);
        } else {
            self.watcher.unwatch(&location.root);
        }
    }

    fn watch(&self, location: &GitLocation) {
        if let Err(error) = self.watcher.watch(location, Arc::new(self.marker.clone())) {
            tracing::warn!(%error, root = %location.root.display(), "worktree refs not watched; its pull request is polled only");
        }
    }
}
