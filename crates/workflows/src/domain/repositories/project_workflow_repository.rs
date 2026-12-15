use crate::domain::model::project_workflow::ProjectWorkflow;
use crate::domain::types::workflow_error::WorkflowError;

/// Port: the workflows set in the app, one per project.
pub trait ProjectWorkflowRepository: Send + Sync {
    /// The project's workflow; `None` when the user set none (the detected convention applies).
    fn find(&self, project_id: &str) -> Result<Option<ProjectWorkflow>, WorkflowError>;

    /// Stores it, replacing the project's previous one.
    fn save(&self, workflow: &ProjectWorkflow) -> Result<(), WorkflowError>;

    /// Forgets the project's workflow (nothing happens when there is none).
    fn remove(&self, project_id: &str) -> Result<(), WorkflowError>;
}
