use serde::Deserialize;

/// What changed in the worktree a directory is in: uncommitted, and on the branch vs its base.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListChangesQuery {
    /// Absolute path of any folder inside the worktree (e.g. the project root).
    pub directory: String,
}
