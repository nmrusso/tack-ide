use projects::ProjectId;

use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::types::run_error::RunError;

/// The run configurations saved per project: the user's own, and the user's changes of
/// detected ones (same key).
pub trait RunConfigurationRepository: Send + Sync {
    /// A project's saved configurations, in the order they were first saved.
    fn list(&self, project_id: ProjectId) -> Result<Vec<RunConfiguration>, RunError>;

    /// Inserts it, or replaces the one with its project and key.
    fn save(&self, configuration: &RunConfiguration) -> Result<(), RunError>;

    /// Removes it; whether there was one.
    fn delete(&self, project_id: ProjectId, key: &RunConfigurationKey) -> Result<bool, RunError>;
}
