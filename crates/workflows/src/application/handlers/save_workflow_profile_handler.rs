use std::sync::Arc;

use crate::application::commands::save_workflow_profile_command::SaveWorkflowProfileCommand;
use crate::application::mappers::workflow_setup_view::WorkflowSetupView;
use crate::application::services::workflow_setup_writer::WorkflowSetupWriter;
use crate::domain::model::project_workflow::ProjectWorkflow;
use crate::domain::types::workflow_error::WorkflowError;

/// Stores a project's workflow in the app (a preset or a profile of the user's own), never in
/// the repository. Refused while the repository has its own profile (it wins). Every working
/// tree of the project is told (`ArtifactsChanged`, no paths).
///
/// Blocking (filesystem, database, git): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct SaveWorkflowProfileHandler {
    writer: Arc<WorkflowSetupWriter>,
}

impl SaveWorkflowProfileHandler {
    pub(crate) fn new(writer: Arc<WorkflowSetupWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(
        &self,
        command: SaveWorkflowProfileCommand,
    ) -> Result<WorkflowSetupView, WorkflowError> {
        let project_id = command.project_id;
        self.writer
            .store(&project_id, || match (command.preset, command.profile) {
                (Some(preset), None) => Ok(ProjectWorkflow::preset(&project_id, preset.into())),
                (None, Some(draft)) => {
                    ProjectWorkflow::custom(&project_id, draft.to_profile_text()?)
                }
                _ => Err(WorkflowError::InvalidInput(
                    "give exactly one of `preset` and `profile`".to_owned(),
                )),
            })
    }
}
