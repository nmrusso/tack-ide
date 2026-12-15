use std::sync::Mutex;

use shared::MutexExt;

use projects::ProjectId;

use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::repositories::run_configuration_repository::RunConfigurationRepository;
use crate::domain::types::run_error::RunError;

/// Run configurations in memory (the application tests).
#[derive(Default)]
pub(crate) struct InMemoryRunConfigurationRepository {
    configurations: Mutex<Vec<RunConfiguration>>,
}

impl RunConfigurationRepository for InMemoryRunConfigurationRepository {
    fn list(&self, project_id: ProjectId) -> Result<Vec<RunConfiguration>, RunError> {
        Ok(self
            .configurations
            .lock_unpoisoned()
            .iter()
            .filter(|configuration| configuration.project_id() == project_id)
            .cloned()
            .collect())
    }

    fn save(&self, configuration: &RunConfiguration) -> Result<(), RunError> {
        let mut configurations = self.configurations.lock_unpoisoned();
        match configurations.iter_mut().find(|saved| {
            saved.project_id() == configuration.project_id() && saved.key() == configuration.key()
        }) {
            Some(saved) => *saved = configuration.clone(),
            None => configurations.push(configuration.clone()),
        }
        Ok(())
    }

    fn delete(&self, project_id: ProjectId, key: &RunConfigurationKey) -> Result<bool, RunError> {
        let mut configurations = self.configurations.lock_unpoisoned();
        let before = configurations.len();
        configurations.retain(|saved| !(saved.project_id() == project_id && saved.key() == key));
        Ok(configurations.len() != before)
    }
}
