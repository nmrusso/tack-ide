use serde::Deserialize;

/// Ask the host about the pull request of the branch a worktree is on, now (on demand).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RefreshPullRequestCommand {
    /// Absolute path of any folder inside the worktree.
    pub worktree_path: String,
}
