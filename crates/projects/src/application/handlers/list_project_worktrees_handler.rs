use crate::application::mappers::project_worktree_view::ProjectWorktreeView;
use crate::application::queries::list_project_worktrees_query::ListProjectWorktreesQuery;
use crate::application::services::worktree_catalog::WorktreeCatalog;
use crate::application::validations::project_id::project_id;
use crate::domain::types::project_error::ProjectError;

/// The worktrees of a project's repository, listed by git now (the main one first; none for a
/// folder outside git). `ProjectWorktreesChanged` is published when they differ from the last
/// listing. Blocking (runs git).
#[derive(Clone)]
pub struct ListProjectWorktreesHandler {
    catalog: WorktreeCatalog,
}

impl ListProjectWorktreesHandler {
    pub(crate) fn new(catalog: WorktreeCatalog) -> Self {
        Self { catalog }
    }

    pub fn handle(
        &self,
        query: ListProjectWorktreesQuery,
    ) -> Result<Vec<ProjectWorktreeView>, ProjectError> {
        let project = self.catalog.project(project_id(&query.project_id)?)?;
        let worktrees = self.catalog.refresh(&project)?;
        Ok(worktrees.iter().map(ProjectWorktreeView::from).collect())
    }
}
