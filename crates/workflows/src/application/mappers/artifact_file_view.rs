use serde::Serialize;

use crate::application::mappers::task_progress_view::TaskProgressView;

/// One file of an artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactFileView {
    /// Relative to the working tree.
    pub path: String,
    pub exists: bool,
    /// For a task list that exists and could be read.
    pub progress: Option<TaskProgressView>,
}
