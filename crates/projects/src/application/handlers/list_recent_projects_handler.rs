use std::cmp::Reverse;
use std::sync::Arc;

use crate::application::mappers::recent_project_view::RecentProjectView;
use crate::application::queries::list_recent_projects_query::ListRecentProjectsQuery;
use crate::domain::repositories::project_repository::ProjectRepository;

/// The most recently opened projects, open ones included (flagged), most recent first, at most
/// `ListRecentProjectsQuery::LIMIT`.
#[derive(Clone)]
pub struct ListRecentProjectsHandler {
    repository: Arc<dyn ProjectRepository>,
}

impl ListRecentProjectsHandler {
    pub(crate) fn new(repository: Arc<dyn ProjectRepository>) -> Self {
        Self { repository }
    }

    pub fn handle(&self, _query: ListRecentProjectsQuery) -> Vec<RecentProjectView> {
        let mut projects = self.repository.all();
        projects.sort_by_key(|project| Reverse((project.last_opened_at(), project.id())));
        projects
            .iter()
            .take(ListRecentProjectsQuery::LIMIT)
            .map(RecentProjectView::from)
            .collect()
    }
}
