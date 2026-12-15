use serde::Deserialize;

/// Trust a project's folder and its worktrees (`trusted: true`), or take the trust back.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetProjectTrustCommand {
    pub project_id: String,
    pub trusted: bool,
}
