use serde::Deserialize;

/// Every skill, command, agent and prompt available to a session working in `root`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListCatalogQuery {
    /// The session's working tree (its active worktree, so a worktree's own copies are
    /// listed); `None` lists only the user's, the enabled plugins' and Codex's.
    pub root: Option<String>,
}
