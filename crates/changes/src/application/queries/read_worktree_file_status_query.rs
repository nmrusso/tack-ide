use serde::Deserialize;

/// The git status of every file that is not clean in the worktree a folder is in, for the file
/// tree's colors.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadWorktreeFileStatusQuery {
    /// Absolute path of any folder inside the worktree (e.g. the file tree's root).
    pub root: String,
}
