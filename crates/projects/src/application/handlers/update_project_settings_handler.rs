use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::update_project_settings_command::UpdateProjectSettingsCommand;
use crate::application::mappers::project_view::ProjectView;
use crate::application::services::worktree_catalog::WorktreeCatalog;
use crate::application::validations::project_id::project_id;
use crate::domain::model::worktree_name_template::WorktreeNameTemplate;
use crate::domain::repositories::project_repository::ProjectRepository;
use crate::domain::types::project_error::ProjectError;
use crate::domain::types::worktree_settings::WorktreeSettings;

/// Changes a project's worktree settings and saves them; returns the project as it is now.
/// Fails with `InvalidNameTemplate` (nothing changes) for a template it cannot fill in, and
/// with `NotAGitRepository` for `create` or `ask` on a project outside git (blocking: asks git).
#[derive(Clone)]
pub struct UpdateProjectSettingsHandler {
    repository: Arc<dyn ProjectRepository>,
    catalog: WorktreeCatalog,
    /// Shared with the open and close handlers: changes of one project never interleave.
    changes: Arc<Mutex<()>>,
}

impl UpdateProjectSettingsHandler {
    pub(crate) fn new(
        repository: Arc<dyn ProjectRepository>,
        catalog: WorktreeCatalog,
        changes: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            repository,
            catalog,
            changes,
        }
    }

    pub fn handle(
        &self,
        command: UpdateProjectSettingsCommand,
    ) -> Result<ProjectView, ProjectError> {
        let id = project_id(&command.project_id)?;
        let settings = WorktreeSettings {
            mode: command.worktree_mode.into(),
            name_template: WorktreeNameTemplate::new(command.worktree_name_template)?,
        };
        let _changing = self.changes.lock_unpoisoned();
        let mut project = self
            .repository
            .get(id)
            .ok_or_else(|| ProjectError::ProjectNotFound(command.project_id.clone()))?;
        if settings.mode.uses_worktrees() && self.catalog.repository_of(&project)?.is_none() {
            return Err(ProjectError::NotAGitRepository(
                project.root().as_path().display().to_string(),
            ));
        }
        if project.change_worktree_settings(settings) {
            self.repository.save(project.clone())?;
            tracing::info!(project_id = %id, mode = project.worktree_settings().mode.as_str(), "project settings changed");
        }
        Ok(ProjectView::from(&project))
    }
}
