use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use shared::{Clock, MutexExt, Timestamp};

use crate::domain::events::pull_request_changed::PullRequestChanged;
use crate::domain::model::branch_key::BranchKey;
use crate::domain::model::branch_pull_request::BranchPullRequest;
use crate::domain::model::pull_request_tracker::PullRequestTracker;
use crate::domain::types::host_answer::HostAnswer;

/// The module's one `PullRequestTracker`, shared by every handler and the git watch, with the
/// clock its rules are applied with. Whoever waits for a branch being fetched is woken when it
/// is done. Cheap to clone.
#[derive(Clone)]
pub(crate) struct TrackedPullRequests {
    inner: Arc<Inner>,
}

struct Inner {
    tracker: Mutex<PullRequestTracker>,
    fetch_done: Condvar,
    clock: Arc<dyn Clock>,
}

impl TrackedPullRequests {
    pub(crate) fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            inner: Arc::new(Inner {
                tracker: Mutex::new(PullRequestTracker::default()),
                fetch_done: Condvar::new(),
                clock,
            }),
        }
    }

    pub(crate) fn now(&self) -> Timestamp {
        self.inner.clock.now()
    }

    /// Runs `change` on the tracker at the current time.
    pub(crate) fn update<R>(
        &self,
        change: impl FnOnce(&mut PullRequestTracker, Timestamp) -> R,
    ) -> R {
        let now = self.now();
        change(&mut self.tracker(), now)
    }

    /// Starts fetching `key` and returns `true`; when it is already being fetched, waits until
    /// that fetch is done and returns `false` (its answer is the tracker's).
    pub(crate) fn begin_fetch_or_wait(&self, key: &BranchKey) -> bool {
        let mut tracker = self.tracker();
        if tracker.begin_fetch(key) {
            return true;
        }
        while tracker.is_fetching(key) {
            tracker = self
                .inner
                .fetch_done
                .wait(tracker)
                .unwrap_or_else(PoisonError::into_inner);
        }
        false
    }

    /// The host answered about `key`: what changed (to announce) and what is known now.
    pub(crate) fn finish_fetch(
        &self,
        key: &BranchKey,
        answer: HostAnswer,
    ) -> (Option<PullRequestChanged>, Option<BranchPullRequest>) {
        let now = self.now();
        let mut tracker = self.tracker();
        let changed = tracker.finish_fetch(key, answer, now);
        let known = tracker.snapshot(key);
        drop(tracker);
        self.inner.fetch_done.notify_all();
        (changed, known)
    }

    /// The fetch of `key` did not happen after all.
    pub(crate) fn cancel_fetch(&self, key: &BranchKey) {
        self.tracker().cancel_fetch(key);
        self.inner.fetch_done.notify_all();
    }

    fn tracker(&self) -> MutexGuard<'_, PullRequestTracker> {
        self.inner.tracker.lock_unpoisoned()
    }
}
