use serde::Serialize;

use crate::domain::types::workflow_source::WorkflowSource;

/// Where the profile in effect comes from: the repository's `.tack/workflow.toml` (`repo`),
/// the project's setting in the app (`app`), Off in the app (`off`), the convention detected
/// in the repository (`detected`), or nowhere (`none`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum WorkflowSourceView {
    Repo,
    App,
    Off,
    Detected,
    None,
}

impl From<WorkflowSource> for WorkflowSourceView {
    fn from(source: WorkflowSource) -> Self {
        match source {
            WorkflowSource::Repo => Self::Repo,
            WorkflowSource::App => Self::App,
            WorkflowSource::Off => Self::Off,
            WorkflowSource::Detected => Self::Detected,
            WorkflowSource::None => Self::None,
        }
    }
}
