use serde::Serialize;

use crate::domain::types::feature_folder::FeatureFolder;

/// A feature folder (`specs/001-photos`), for the Artifacts header's picker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowFeatureView {
    pub name: String,
    /// The latest change in the folder, ms since the Unix epoch.
    #[specta(type = specta_typescript::Number)]
    pub modified_ms: u64,
}

impl From<&FeatureFolder> for WorkflowFeatureView {
    fn from(folder: &FeatureFolder) -> Self {
        Self {
            name: folder.name.clone(),
            modified_ms: folder.modified_ms,
        }
    }
}
