use std::path::{Path, PathBuf};

use crate::application::ports::workflow_projects::WorkflowProjects;

/// No projects known (until `wiring` is given the Project module): nothing is set per project,
/// only repository files and detection apply.
#[derive(Debug, Default)]
pub(crate) struct NoWorkflowProjects;

impl WorkflowProjects for NoWorkflowProjects {
    fn root_of(&self, _project_id: &str) -> Option<PathBuf> {
        None
    }

    fn project_of(&self, _root: &Path) -> Option<String> {
        None
    }
}
