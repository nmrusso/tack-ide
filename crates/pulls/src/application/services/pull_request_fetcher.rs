use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;

use shared::{EventBus, MutexExt};

use crate::application::ports::code_host::CodeHost;
use crate::application::services::fetch_permits::FetchPermits;
use crate::application::services::tracked_pull_requests::TrackedPullRequests;
use crate::domain::events::pull_request_changed::PullRequestChanged;
use crate::domain::model::branch_key::BranchKey;
use crate::domain::model::branch_pull_request::BranchPullRequest;
use crate::domain::types::host_answer::HostAnswer;

/// Asks the host about branches: once per branch at a time (a second asker waits for the
/// first answer), at most `MAX_IN_FLIGHT` calls at a time, none while the host is left alone
/// after a rate limit. News is published as `PullRequestChanged`.
#[derive(Clone)]
pub(crate) struct PullRequestFetcher {
    host: Arc<dyn CodeHost>,
    tracked: TrackedPullRequests,
    permits: Arc<FetchPermits>,
    changed: Arc<dyn EventBus<PullRequestChanged>>,
}

impl PullRequestFetcher {
    /// The most host calls (`gh` processes) at a time.
    pub(crate) const MAX_IN_FLIGHT: usize = 4;

    pub(crate) fn new(
        host: Arc<dyn CodeHost>,
        tracked: TrackedPullRequests,
        changed: Arc<dyn EventBus<PullRequestChanged>>,
    ) -> Self {
        Self {
            host,
            tracked,
            permits: Arc::new(FetchPermits::new(Self::MAX_IN_FLIGHT)),
            changed,
        }
    }

    /// Asks about `key` from the worktree at `worktree` (or waits for the ask already under
    /// way) and returns what is known then. Blocking.
    pub(crate) fn fetch(&self, key: &BranchKey, worktree: &Path) -> Option<BranchPullRequest> {
        let backing_off = self.tracked.update(|tracker, now| {
            let backing_off = tracker.is_backing_off(now);
            backing_off.then(|| tracker.snapshot(key))
        });
        if let Some(known) = backing_off {
            return known;
        }
        if !self.tracked.begin_fetch_or_wait(key) {
            return self.tracked.update(|tracker, _| tracker.snapshot(key));
        }
        let permit = self.permits.acquire();
        // A call that waited for its place may find the host refused meanwhile.
        if self
            .tracked
            .update(|tracker, now| tracker.is_backing_off(now))
        {
            drop(permit);
            self.tracked.cancel_fetch(key);
            return self.tracked.update(|tracker, _| tracker.snapshot(key));
        }
        let answer = self.host.pull_request(worktree, key);
        drop(permit);
        match &answer {
            HostAnswer::RateLimited => {
                tracing::warn!(branch = %key, "GitHub rate limit: pull requests paused");
            }
            HostAnswer::Failed(reason) => {
                tracing::warn!(branch = %key, %reason, "pull request status not read");
            }
            _ => {}
        }
        let (changed, known) = self.tracked.finish_fetch(key, answer);
        if let Some(changed) = changed {
            self.changed.publish(changed);
        }
        known
    }

    /// Asks about every `(branch, worktree)`, `MAX_IN_FLIGHT` at a time, and returns once all
    /// are answered. Blocking.
    pub(crate) fn fetch_all(&self, due: Vec<(BranchKey, PathBuf)>) {
        let workers = due.len().min(Self::MAX_IN_FLIGHT);
        // Popped from the end: reversed, they are asked in the order given.
        let queue = Mutex::new(due.into_iter().rev().collect::<Vec<_>>());
        let next = || queue.lock_unpoisoned().pop();
        thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    while let Some((key, worktree)) = next() {
                        self.fetch(&key, &worktree);
                    }
                });
            }
        });
    }
}
