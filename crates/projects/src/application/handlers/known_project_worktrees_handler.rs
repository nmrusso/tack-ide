use crate::application::mappers::project_worktree_view::ProjectWorktreeView;
use crate::application::queries::known_project_worktrees_query::KnownProjectWorktreesQuery;
use crate::application::services::worktree_catalog::WorktreeCatalog;

/// The worktrees of a project as last listed; listed now (blocking, git) only the first time.
/// Empty for an unknown project or when git cannot list them. Cheap otherwise: other modules
/// call it on every tool call they attribute.
#[derive(Clone)]
pub struct KnownProjectWorktreesHandler {
    catalog: WorktreeCatalog,
}

impl KnownProjectWorktreesHandler {
    pub(crate) fn new(catalog: WorktreeCatalog) -> Self {
        Self { catalog }
    }

    pub fn handle(&self, query: KnownProjectWorktreesQuery) -> Vec<ProjectWorktreeView> {
        let listed = self
            .catalog
            .project(query.project_id)
            .and_then(|project| self.catalog.known(&project));
        match listed {
            Ok(worktrees) => worktrees.iter().map(ProjectWorktreeView::from).collect(),
            Err(error) => {
                tracing::debug!(%error, project_id = %query.project_id, "no worktrees known");
                Vec::new()
            }
        }
    }
}
