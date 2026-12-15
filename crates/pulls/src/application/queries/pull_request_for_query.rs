use serde::Deserialize;

/// The pull request of the branch a worktree is on (asked for when not known or older than a
/// minute).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PullRequestForQuery {
    /// Absolute path of any folder inside the worktree.
    pub worktree_path: String,
}
