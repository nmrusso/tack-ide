use serde::Deserialize;

/// Whether a folder (a project's root, one of its worktrees, a session's folder) is trusted, and
/// by which project.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetFolderTrustQuery {
    /// Absolute path of the folder; symlinks and `..` are resolved.
    pub path: String,
}
