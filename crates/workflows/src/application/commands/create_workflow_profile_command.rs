use serde::Deserialize;

/// Give a project the bundled SDD profile (`.tack/workflow.toml`); never overwrites one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CreateWorkflowProfileCommand {
    /// Absolute path of the working tree.
    pub root: String,
}
