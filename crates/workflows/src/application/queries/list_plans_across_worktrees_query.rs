use serde::Deserialize;

/// Every plan (`tasks` artifact) in the repository and its worktrees, with progress.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListPlansAcrossWorktreesQuery {
    /// Absolute path of any working tree of the repository; its profile is used.
    pub root: String,
}
