use shared::RootAllowList;

use crate::application::mappers::pull_request_view::PullRequestView;
use crate::application::queries::pull_request_for_query::PullRequestForQuery;
use crate::application::services::branch_lookup::BranchLookup;
use crate::application::services::pull_request_fetcher::PullRequestFetcher;
use crate::application::services::tracked_pull_requests::TrackedPullRequests;
use crate::application::validations::known_folder::known_folder;
use crate::domain::types::pulls_error::PullsError;

/// The pull request of the branch a worktree is on (or was on, for a tracked one removed since):
/// what is known when it is recent enough (`PullRequestTracker::is_fresh`), else asked now (once per branch however many ask at the same time).
/// `None` for a folder in no git worktree, a detached `HEAD`, the repository's default branch
/// (never asked about), or when the host never answered.
/// Blocking (git, `gh`).
#[derive(Clone)]
pub struct PullRequestForHandler {
    branches: BranchLookup,
    tracked: TrackedPullRequests,
    fetcher: PullRequestFetcher,
    roots: RootAllowList,
}

impl PullRequestForHandler {
    pub(crate) fn new(
        branches: BranchLookup,
        tracked: TrackedPullRequests,
        fetcher: PullRequestFetcher,
        roots: RootAllowList,
    ) -> Self {
        Self {
            branches,
            tracked,
            fetcher,
            roots,
        }
    }

    pub fn handle(
        &self,
        query: PullRequestForQuery,
    ) -> Result<Option<PullRequestView>, PullsError> {
        let folder = known_folder(&query.worktree_path, &self.roots)?;
        let Some((key, root)) = self.branches.of(&folder)? else {
            return Ok(None);
        };
        let fresh = self.tracked.update(|tracker, now| {
            tracker
                .is_fresh(&key, now)
                .then(|| tracker.snapshot(&key))
                .flatten()
        });
        let known = match fresh {
            Some(known) => Some(known),
            None => self.fetcher.fetch(&key, &root),
        };
        Ok(known.as_ref().map(PullRequestView::from))
    }
}
