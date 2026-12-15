use std::sync::Arc;

use crate::application::commands::set_workflow_off_command::SetWorkflowOffCommand;
use crate::application::mappers::workflow_setup_view::WorkflowSetupView;
use crate::application::services::workflow_setup_writer::WorkflowSetupWriter;
use crate::domain::model::project_workflow::ProjectWorkflow;
use crate::domain::types::workflow_error::WorkflowError;

/// Turns a project's workflow off in the app, or forgets the app's setting (back to the
/// detected convention). Turning it off is refused while the repository has its own profile
/// (it wins). Every working tree of the project is told (`ArtifactsChanged`, no paths).
///
/// Blocking (filesystem, database, git): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct SetWorkflowOffHandler {
    writer: Arc<WorkflowSetupWriter>,
}

impl SetWorkflowOffHandler {
    pub(crate) fn new(writer: Arc<WorkflowSetupWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(
        &self,
        command: SetWorkflowOffCommand,
    ) -> Result<WorkflowSetupView, WorkflowError> {
        let project_id = command.project_id;
        if command.off {
            self.writer
                .store(&project_id, || Ok(ProjectWorkflow::off(&project_id)))
        } else {
            self.writer.forget(&project_id)
        }
    }
}
