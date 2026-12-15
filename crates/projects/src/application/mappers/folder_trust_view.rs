use serde::Serialize;

use crate::domain::types::trust_scope::TrustScope;

/// Whether a folder is trusted, and the project that decides it: trusting that project
/// (`setProjectTrust`) trusts the folder. `projectId` is `null` for a folder in no known project,
/// which is always untrusted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FolderTrustView {
    pub trusted: bool,
    pub project_id: Option<String>,
}

impl From<Option<&TrustScope>> for FolderTrustView {
    fn from(deciding: Option<&TrustScope>) -> Self {
        Self {
            trusted: deciding.is_some_and(|scope| scope.trusted),
            project_id: deciding.map(|scope| scope.project_id.to_string()),
        }
    }
}
