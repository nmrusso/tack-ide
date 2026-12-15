use serde::Deserialize;

/// The differences between two worktrees of one repository, from `left` to `right`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CompareWorktreesQuery {
    /// Root (or any folder) of the first worktree.
    pub left: String,
    /// Root (or any folder) of the second worktree; same repository as `left`.
    pub right: String,
}
