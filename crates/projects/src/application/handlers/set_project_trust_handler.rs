use std::sync::{Arc, Mutex};

use shared::{EventBus, MutexExt};

use crate::application::commands::set_project_trust_command::SetProjectTrustCommand;
use crate::application::mappers::project_view::ProjectView;
use crate::application::validations::project_id::project_id;
use crate::domain::events::project_trust_changed::ProjectTrustChanged;
use crate::domain::repositories::project_repository::ProjectRepository;
use crate::domain::types::project_error::ProjectError;

/// Trusts a project or takes the trust back, saves it and publishes `ProjectTrustChanged`
/// (nothing when it was already so); returns the project as it is now.
#[derive(Clone)]
pub struct SetProjectTrustHandler {
    repository: Arc<dyn ProjectRepository>,
    trust_changed: Arc<dyn EventBus<ProjectTrustChanged>>,
    /// Shared with the other handlers that change a project: changes never interleave.
    changes: Arc<Mutex<()>>,
}

impl SetProjectTrustHandler {
    pub(crate) fn new(
        repository: Arc<dyn ProjectRepository>,
        trust_changed: Arc<dyn EventBus<ProjectTrustChanged>>,
        changes: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            repository,
            trust_changed,
            changes,
        }
    }

    pub fn handle(&self, command: SetProjectTrustCommand) -> Result<ProjectView, ProjectError> {
        let id = project_id(&command.project_id)?;
        let _changing = self.changes.lock_unpoisoned();
        let mut project = self
            .repository
            .get(id)
            .ok_or_else(|| ProjectError::ProjectNotFound(command.project_id.clone()))?;
        if project.change_trust(command.trusted) {
            self.repository.save(project.clone())?;
            self.trust_changed.publish(ProjectTrustChanged {
                project_id: id,
                trusted: command.trusted,
            });
            tracing::info!(project_id = %id, trusted = command.trusted, "project trust changed");
        }
        Ok(ProjectView::from(&project))
    }
}
