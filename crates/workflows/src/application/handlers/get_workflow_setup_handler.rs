use std::sync::Arc;

use crate::application::mappers::workflow_setup_view::WorkflowSetupView;
use crate::application::queries::get_workflow_setup_query::GetWorkflowSetupQuery;
use crate::application::services::workflow_setup_reader::WorkflowSetupReader;
use crate::domain::types::workflow_error::WorkflowError;

/// How a project's workflow is set up (Project settings → Artifacts).
///
/// Blocking (filesystem, database): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct GetWorkflowSetupHandler {
    setup: Arc<WorkflowSetupReader>,
}

impl GetWorkflowSetupHandler {
    pub(crate) fn new(setup: Arc<WorkflowSetupReader>) -> Self {
        Self { setup }
    }

    pub fn handle(&self, query: GetWorkflowSetupQuery) -> Result<WorkflowSetupView, WorkflowError> {
        self.setup.read(&query.project_id)
    }
}
