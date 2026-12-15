use crate::application::commands::refresh_due_pull_requests_command::RefreshDuePullRequestsCommand;
use crate::application::services::pull_request_fetcher::PullRequestFetcher;
use crate::application::services::tracked_pull_requests::TrackedPullRequests;
use crate::application::services::worktree_branches::WorktreeBranches;

/// Reads again the branch of every tracked worktree whose `HEAD` moved, then asks the host about
/// every tracked branch that is due (`PullRequestTracker::due`), a few at a time. Blocking
/// (git, `gh`): the polling job runs it.
#[derive(Clone)]
pub struct RefreshDuePullRequestsHandler {
    branches: WorktreeBranches,
    tracked: TrackedPullRequests,
    fetcher: PullRequestFetcher,
}

impl RefreshDuePullRequestsHandler {
    pub(crate) fn new(
        branches: WorktreeBranches,
        tracked: TrackedPullRequests,
        fetcher: PullRequestFetcher,
    ) -> Self {
        Self {
            branches,
            tracked,
            fetcher,
        }
    }

    pub fn handle(&self, _command: RefreshDuePullRequestsCommand) {
        for root in self.tracked.update(|tracker, _| tracker.stale_branches()) {
            let read = self.branches.branch(&root);
            self.tracked.update(|tracker, now| match read {
                Ok(branch) => tracker.branch_found(&root, branch, now),
                Err(error) => {
                    tracing::debug!(%error, root = %root.display(), "worktree branch not read");
                    tracker.branch_unreadable(&root);
                }
            });
        }
        let due = self.tracked.update(|tracker, now| tracker.due(now));
        if !due.is_empty() {
            self.fetcher.fetch_all(due);
        }
    }
}
