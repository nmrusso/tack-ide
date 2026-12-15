use std::io;
use std::time::Duration;

use shared::{FirstTick, PeriodicJob};

use crate::application::commands::refresh_due_pull_requests_command::RefreshDuePullRequestsCommand;
use crate::application::commands::sync_tracked_worktrees_command::SyncTrackedWorktreesCommand;
use crate::application::handlers::refresh_due_pull_requests_handler::RefreshDuePullRequestsHandler;
use crate::application::handlers::sync_tracked_worktrees_handler::SyncTrackedWorktreesHandler;

/// On its own thread: `SyncTrackedWorktrees` once (where work is when the app starts; events
/// keep it current), then `RefreshDuePullRequests` every `every` until stopped (or dropped).
/// Which branches are due is the tracker's rule; the tick only bounds how late a refresh is.
pub(crate) struct PullRequestPollingJob {
    job: PeriodicJob,
}

impl PullRequestPollingJob {
    pub(crate) fn start(
        sync: SyncTrackedWorktreesHandler,
        handler: RefreshDuePullRequestsHandler,
        every: Duration,
    ) -> io::Result<Self> {
        let mut synced = false;
        let job = PeriodicJob::start("pulls-polling", every, FirstTick::Immediately, move || {
            if synced {
                handler.handle(RefreshDuePullRequestsCommand {});
            } else {
                sync.handle(SyncTrackedWorktreesCommand {});
                synced = true;
            }
        })?;
        Ok(Self { job })
    }

    /// Ends the job: no refresh starts after it. A refresh under way is not waited for (its
    /// `gh` calls may take seconds; quitting must not). Idempotent.
    pub(crate) fn stop(&self) {
        self.job.stop_detached();
    }
}

impl Drop for PullRequestPollingJob {
    fn drop(&mut self) {
        self.stop();
    }
}
