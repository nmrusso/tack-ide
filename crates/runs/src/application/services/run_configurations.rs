use std::path::Path;
use std::sync::Arc;

use projects::ProjectId;

use crate::application::services::run_detection::RunDetection;
use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::repositories::run_configuration_repository::RunConfigurationRepository;
use crate::domain::types::run_error::RunError;

/// A project's run configurations in a worktree: the ones detected in its files (a saved change
/// of one stands in its place), then the user's own.
#[derive(Clone)]
pub(crate) struct RunConfigurations {
    repository: Arc<dyn RunConfigurationRepository>,
    detection: RunDetection,
}

impl RunConfigurations {
    pub(crate) fn new(
        repository: Arc<dyn RunConfigurationRepository>,
        detection: RunDetection,
    ) -> Self {
        Self {
            repository,
            detection,
        }
    }

    /// Detected in `worktree` (none without one) and saved, as described above; each with
    /// whether it is saved in the app.
    pub(crate) fn all(
        &self,
        project_id: ProjectId,
        worktree: Option<&Path>,
    ) -> Result<Vec<(RunConfiguration, bool)>, RunError> {
        let mut saved = self.repository.list(project_id)?;
        let detected = worktree
            .map(|worktree| self.detection.detect(project_id, worktree))
            .unwrap_or_default();
        let mut all = Vec::with_capacity(saved.len() + detected.len());
        for configuration in detected {
            match saved
                .iter()
                .position(|changed| changed.key() == configuration.key())
            {
                Some(index) => all.push((saved.remove(index), true)),
                None => all.push((configuration, false)),
            }
        }
        // Saved changes of configurations not detected here, then the user's own.
        saved.sort_by_key(|configuration| !configuration.is_detected());
        all.extend(saved.into_iter().map(|configuration| (configuration, true)));
        Ok(all)
    }

    /// Configuration `key` of the project, as `worktree`'s files describe it.
    pub(crate) fn find(
        &self,
        project_id: ProjectId,
        key: &RunConfigurationKey,
        worktree: Option<&Path>,
    ) -> Result<RunConfiguration, RunError> {
        self.all(project_id, worktree)?
            .into_iter()
            .map(|(configuration, _)| configuration)
            .find(|configuration| configuration.key() == key)
            .ok_or_else(|| RunError::ConfigurationNotFound(key.clone()))
    }

    pub(crate) fn save(&self, configuration: &RunConfiguration) -> Result<(), RunError> {
        self.repository.save(configuration)
    }

    pub(crate) fn delete(
        &self,
        project_id: ProjectId,
        key: &RunConfigurationKey,
    ) -> Result<bool, RunError> {
        self.repository.delete(project_id, key)
    }
}
