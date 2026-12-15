use std::sync::{Arc, Mutex};

use shared::{EventBus, MutexExt};

use crate::application::commands::close_project_command::CloseProjectCommand;
use crate::domain::events::project_closed::ProjectClosed;
use crate::domain::model::project::ProjectId;
use crate::domain::repositories::project_repository::ProjectRepository;
use crate::domain::types::project_error::ProjectError;

/// Closes an open project; closing a closed one does nothing.
#[derive(Clone)]
pub struct CloseProjectHandler {
    repository: Arc<dyn ProjectRepository>,
    closed: Arc<dyn EventBus<ProjectClosed>>,
    /// Shared with `OpenProjectHandler`: an open and a close of one project never interleave.
    changes: Arc<Mutex<()>>,
}

impl CloseProjectHandler {
    pub(crate) fn new(
        repository: Arc<dyn ProjectRepository>,
        closed: Arc<dyn EventBus<ProjectClosed>>,
        changes: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            repository,
            closed,
            changes,
        }
    }

    pub fn handle(&self, command: CloseProjectCommand) -> Result<(), ProjectError> {
        let id = ProjectId::parse(&command.project_id)
            .map_err(|_| ProjectError::InvalidId(command.project_id.clone()))?;

        let _changing = self.changes.lock_unpoisoned();
        let mut project = self
            .repository
            .get(id)
            .ok_or_else(|| ProjectError::ProjectNotFound(command.project_id.clone()))?;
        if !project.close() {
            return Ok(());
        }
        self.repository.save(project)?;
        self.closed.publish(ProjectClosed { project_id: id });
        tracing::info!(project_id = %id, "project closed");
        Ok(())
    }
}
