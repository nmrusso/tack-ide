use std::collections::HashMap;
use std::sync::Mutex;

use shared::MutexExt;

use crate::domain::model::project::{Project, ProjectId};
use crate::domain::model::project_root::ProjectRoot;
use crate::domain::repositories::project_repository::ProjectRepository;
use crate::domain::types::project_error::ProjectError;

/// Projects in memory: they only live as long as the app (the application tests use it;
/// the app persists them with `SqliteProjectRepository`).
#[derive(Default)]
pub(crate) struct InMemoryProjectRepository {
    projects: Mutex<HashMap<ProjectId, Project>>,
}

impl ProjectRepository for InMemoryProjectRepository {
    fn save(&self, project: Project) -> Result<(), ProjectError> {
        self.projects
            .lock_unpoisoned()
            .insert(project.id(), project);
        Ok(())
    }

    fn get(&self, id: ProjectId) -> Option<Project> {
        self.projects.lock_unpoisoned().get(&id).cloned()
    }

    fn find_by_root(&self, root: &ProjectRoot) -> Option<Project> {
        self.projects
            .lock_unpoisoned()
            .values()
            .find(|project| project.is_rooted_at(root))
            .cloned()
    }

    fn all(&self) -> Vec<Project> {
        self.projects.lock_unpoisoned().values().cloned().collect()
    }
}
