use serde::Serialize;

use crate::domain::model::at_risk_file::AtRiskFile;

/// A file changed in two or more worktrees: a merge conflict in the making.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AtRiskFileView {
    /// Relative to the worktree roots.
    pub path: String,
    /// The roots of the worktrees that changed it.
    pub worktrees: Vec<String>,
}

impl From<&AtRiskFile> for AtRiskFileView {
    fn from(file: &AtRiskFile) -> Self {
        Self {
            path: file.path.to_string(),
            worktrees: file
                .worktrees
                .iter()
                .map(|root| root.display().to_string())
                .collect(),
        }
    }
}
