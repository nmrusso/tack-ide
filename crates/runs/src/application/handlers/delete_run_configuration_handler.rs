use crate::application::commands::delete_run_configuration_command::DeleteRunConfigurationCommand;
use crate::application::services::run_configurations::RunConfigurations;
use crate::application::validations::ids::project_id;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::types::run_error::RunError;

/// Deletes a saved run configuration (a saved change of a detected one: the detected one is
/// back). A detected one with no saved change cannot be deleted. Blocking (database).
#[derive(Clone)]
pub struct DeleteRunConfigurationHandler {
    configurations: RunConfigurations,
}

impl DeleteRunConfigurationHandler {
    pub(crate) fn new(configurations: RunConfigurations) -> Self {
        Self { configurations }
    }

    pub fn handle(&self, command: DeleteRunConfigurationCommand) -> Result<(), RunError> {
        let project_id = project_id(&command.project_id)?;
        let key = RunConfigurationKey::parse(&command.key)?;
        if self.configurations.delete(project_id, &key)? {
            tracing::info!(%key, %project_id, "run configuration deleted");
            Ok(())
        } else if key.is_user_defined() {
            Err(RunError::ConfigurationNotFound(key))
        } else {
            Err(RunError::DetectedConfiguration(key))
        }
    }
}
