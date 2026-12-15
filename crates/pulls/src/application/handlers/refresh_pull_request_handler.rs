use shared::RootAllowList;

use crate::application::commands::refresh_pull_request_command::RefreshPullRequestCommand;
use crate::application::mappers::pull_request_view::PullRequestView;
use crate::application::services::branch_lookup::BranchLookup;
use crate::application::services::pull_request_fetcher::PullRequestFetcher;
use crate::application::validations::known_folder::known_folder;
use crate::domain::types::pulls_error::PullsError;

/// Asks the host about the pull request of the branch a worktree is on, now (on demand; still
/// once per branch at a time and not while the host is left alone after a rate limit), and
/// returns what is known then (`None` like `PullRequestFor`). News is announced as usual.
/// Blocking (git, `gh`).
#[derive(Clone)]
pub struct RefreshPullRequestHandler {
    branches: BranchLookup,
    fetcher: PullRequestFetcher,
    roots: RootAllowList,
}

impl RefreshPullRequestHandler {
    pub(crate) fn new(
        branches: BranchLookup,
        fetcher: PullRequestFetcher,
        roots: RootAllowList,
    ) -> Self {
        Self {
            branches,
            fetcher,
            roots,
        }
    }

    pub fn handle(
        &self,
        command: RefreshPullRequestCommand,
    ) -> Result<Option<PullRequestView>, PullsError> {
        let folder = known_folder(&command.worktree_path, &self.roots)?;
        let Some((key, root)) = self.branches.of(&folder)? else {
            return Ok(None);
        };
        Ok(self
            .fetcher
            .fetch(&key, &root)
            .as_ref()
            .map(PullRequestView::from))
    }
}
