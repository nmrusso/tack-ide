use crate::application::mappers::run_configuration_view::RunConfigurationView;
use crate::application::queries::list_run_configurations_query::ListRunConfigurationsQuery;
use crate::application::services::run_configurations::RunConfigurations;
use crate::application::validations::ids::project_id;
use crate::application::validations::worktree_path::worktree_path;
use crate::domain::types::run_error::RunError;

/// Lists a project's run configurations as a worktree has them (reads its files and the
/// database). Blocking.
#[derive(Clone)]
pub struct ListRunConfigurationsHandler {
    configurations: RunConfigurations,
}

impl ListRunConfigurationsHandler {
    pub(crate) fn new(configurations: RunConfigurations) -> Self {
        Self { configurations }
    }

    pub fn handle(
        &self,
        query: ListRunConfigurationsQuery,
    ) -> Result<Vec<RunConfigurationView>, RunError> {
        let project_id = project_id(&query.project_id)?;
        let worktree = query.worktree.as_deref().map(worktree_path).transpose()?;
        Ok(self
            .configurations
            .all(project_id, worktree.as_deref())?
            .iter()
            .map(|(configuration, saved)| RunConfigurationView::of(configuration, *saved))
            .collect())
    }
}
