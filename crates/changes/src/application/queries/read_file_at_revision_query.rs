use serde::Deserialize;

/// One side of a file diff: the file at a revision, or on disk.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadFileAtRevisionQuery {
    /// Absolute path of any folder inside the worktree.
    pub directory: String,
    /// Relative to the worktree root, as the change lists give it.
    pub path: String,
    /// A commit id, `HEAD` or a branch; `null` reads the file on disk (the working tree).
    pub revision: Option<String>,
}
