use serde::Deserialize;

/// The changes of every worktree of the repository a directory is in, with the files changed in
/// more than one of them (at risk).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListWorktreeChangesQuery {
    /// Absolute path of any folder inside any worktree of the repository.
    pub directory: String,
}
