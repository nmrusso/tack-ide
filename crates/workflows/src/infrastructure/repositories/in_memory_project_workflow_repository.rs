use std::collections::HashMap;
use std::sync::Mutex;

use shared::MutexExt;

use crate::domain::model::project_workflow::ProjectWorkflow;
use crate::domain::repositories::project_workflow_repository::ProjectWorkflowRepository;
use crate::domain::types::workflow_error::WorkflowError;

/// Project workflows in memory (until `wiring` is given the database; tests).
// Every update is a single call: the map stays consistent even if a holder panicked.
#[derive(Default)]
pub(crate) struct InMemoryProjectWorkflowRepository {
    workflows: Mutex<HashMap<String, ProjectWorkflow>>,
}

impl ProjectWorkflowRepository for InMemoryProjectWorkflowRepository {
    fn find(&self, project_id: &str) -> Result<Option<ProjectWorkflow>, WorkflowError> {
        Ok(self.workflows.lock_unpoisoned().get(project_id).cloned())
    }

    fn save(&self, workflow: &ProjectWorkflow) -> Result<(), WorkflowError> {
        self.workflows
            .lock_unpoisoned()
            .insert(workflow.project_id().to_owned(), workflow.clone());
        Ok(())
    }

    fn remove(&self, project_id: &str) -> Result<(), WorkflowError> {
        self.workflows.lock_unpoisoned().remove(project_id);
        Ok(())
    }
}
