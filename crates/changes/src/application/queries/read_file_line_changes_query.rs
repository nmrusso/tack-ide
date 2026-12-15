use serde::Deserialize;

/// The lines of a file on disk that differ from `HEAD`, for the editor gutter.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadFileLineChangesQuery {
    /// Absolute path of any folder inside the worktree.
    pub root: String,
    /// Relative to the worktree root, as `worktreeFileStatus` gives it.
    pub path: String,
}
