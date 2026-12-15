use changes::{GitLocation, GitStateListener, RefreshReason};

use crate::application::services::tracked_pull_requests::TrackedPullRequests;

/// Told by the git watch of each tracked worktree: a change of its repository's refs (a push,
/// a commit, a fetch) makes its branches due soon; a moved `HEAD` also has its branch read
/// again. Index-only changes are ignored. The next `RefreshDuePullRequests` acts on it.
#[derive(Clone)]
pub(crate) struct GitChangeMarker {
    tracked: TrackedPullRequests,
}

impl GitChangeMarker {
    pub(crate) fn new(tracked: TrackedPullRequests) -> Self {
        Self { tracked }
    }
}

impl GitStateListener for GitChangeMarker {
    fn git_state_changed(&self, location: &GitLocation, reasons: &[RefreshReason]) {
        let head_moved = reasons.contains(&RefreshReason::Head);
        if !head_moved && !reasons.contains(&RefreshReason::Refs) {
            return;
        }
        self.tracked.update(|tracker, now| {
            if head_moved {
                tracker.head_moved(&location.root);
            }
            tracker.git_changed(&location.repository, now);
        });
    }
}
