use std::sync::Arc;

use crate::application::mappers::project_view::ProjectView;
use crate::application::queries::list_open_projects_query::ListOpenProjectsQuery;
use crate::domain::model::project::Project;
use crate::domain::repositories::project_repository::ProjectRepository;

/// The open projects, oldest opened first. Cheap (in memory); `Clone` so other modules' adapters
/// can hold it.
#[derive(Clone)]
pub struct ListOpenProjectsHandler {
    repository: Arc<dyn ProjectRepository>,
}

impl ListOpenProjectsHandler {
    pub(crate) fn new(repository: Arc<dyn ProjectRepository>) -> Self {
        Self { repository }
    }

    pub fn handle(&self, _query: ListOpenProjectsQuery) -> Vec<ProjectView> {
        let mut open: Vec<_> = self
            .repository
            .all()
            .into_iter()
            .filter(Project::is_open)
            .collect();
        open.sort_by_key(|project| (project.last_opened_at(), project.id()));
        open.iter().map(ProjectView::from).collect()
    }
}
