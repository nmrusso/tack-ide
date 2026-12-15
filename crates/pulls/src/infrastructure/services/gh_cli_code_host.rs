use std::path::Path;

use crate::application::ports::code_host::CodeHost;
use crate::domain::model::branch_key::BranchKey;
use crate::domain::types::host_answer::HostAnswer;
use crate::domain::types::host_availability::HostAvailability;
use crate::infrastructure::mappers::gh_failure::host_failure;
use crate::infrastructure::mappers::gh_pull_request_json::{FIELDS, branch_pull_request};
use crate::infrastructure::mappers::gh_review_threads_json::{QUERY, unresolved_threads};
use crate::infrastructure::services::gh_cli::{GhCli, GhFolder, GhRun};

/// `CodeHost` on GitHub through the user's `gh` CLI, read-only:
/// `gh pr list --head <branch> --state all --json …` (the open pull request, else the newest),
/// then, for an open one, `gh api graphql` for its unresolved review threads (left unknown when
/// that call fails). Asked from the worktree, else (its folder is gone) from the repository.
pub(crate) struct GhCliCodeHost {
    gh: GhCli,
}

impl GhCliCodeHost {
    /// How many pull requests of a branch are listed to find its open one.
    const LISTED: &str = "10";

    pub(crate) fn new(gh: GhCli) -> Self {
        Self { gh }
    }

    fn unresolved_threads(&self, folder: GhFolder<'_>, url: &str) -> Option<u32> {
        let query = format!("query={QUERY}");
        let url = format!("url={url}");
        let args = ["api", "graphql", "-f", &query, "-f", &url];
        match self.gh.run(folder, &args) {
            GhRun::Finished(output) if output.status.success() => {
                unresolved_threads(&output.stdout)
            }
            GhRun::Finished(output) => {
                tracing::debug!(stderr = %output.stderr, "review threads not read");
                None
            }
            GhRun::Missing => None,
            GhRun::Failed(reason) => {
                tracing::debug!(%reason, "review threads not read");
                None
            }
        }
    }
}

impl CodeHost for GhCliCodeHost {
    fn pull_request(&self, worktree: &Path, key: &BranchKey) -> HostAnswer {
        let folder = if worktree.is_dir() {
            GhFolder::Worktree(worktree)
        } else {
            GhFolder::GitDir(key.repository())
        };
        let args = [
            "pr",
            "list",
            "--head",
            key.branch(),
            "--state",
            "all",
            "--limit",
            Self::LISTED,
            "--json",
            FIELDS,
        ];
        let output = match self.gh.run(folder, &args) {
            GhRun::Finished(output) => output,
            GhRun::Missing => return HostAnswer::Unavailable(HostAvailability::GhMissing),
            GhRun::Failed(reason) => return HostAnswer::Failed(reason),
        };
        if !output.status.success() {
            return host_failure(output.status.code(), &output.stderr);
        }
        match branch_pull_request(&output.stdout) {
            Ok(Some(mut status)) => {
                if status.is_open() {
                    status.unresolved_threads = self.unresolved_threads(folder, &status.url);
                }
                HostAnswer::PullRequest(Box::new(status))
            }
            Ok(None) => HostAnswer::NoPullRequest,
            Err(reason) => HostAnswer::Failed(reason),
        }
    }
}
