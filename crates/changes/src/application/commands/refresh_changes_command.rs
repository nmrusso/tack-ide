use serde::Deserialize;

/// Announce that the changes of a worktree may be different (`ChangesUpdated`), so every view
/// of them reads them again.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RefreshChangesCommand {
    /// Absolute path of any folder inside the worktree.
    pub directory: String,
}
