use std::path::PathBuf;

use crate::application::queries::find_containing_worktree_query::FindContainingWorktreeQuery;
use crate::application::services::worktree_catalog::WorktreeCatalog;
use crate::domain::services::worktree_attribution;
use crate::domain::types::project_worktree::ProjectWorktree;

/// The worktree of a project (as last listed; its folder gone: left out) containing the most
/// recent of the paths that is in one (`worktree_attribution`: the longest prefix wins, `..`
/// resolved, relative paths and unlisted `.claude/worktrees/<name>` folders ignored). `None` when
/// none is, or the project is unknown or outside git. A path the listing may be behind on (in an
/// unlisted `.claude/worktrees/<name>`, or outside every worktree: one an agent just created)
/// lists the worktrees again first, at most once a second per hint. Cheap once listed: other
/// modules call it on every tool call they attribute.
#[derive(Clone)]
pub struct FindContainingWorktreeHandler {
    catalog: WorktreeCatalog,
}

impl FindContainingWorktreeHandler {
    pub(crate) fn new(catalog: WorktreeCatalog) -> Self {
        Self { catalog }
    }

    pub fn handle(&self, query: FindContainingWorktreeQuery) -> Option<PathBuf> {
        if query.paths.is_empty() {
            return None;
        }
        let project = match self.catalog.project(query.project_id) {
            Ok(project) => project,
            Err(error) => {
                tracing::debug!(%error, project_id = %query.project_id, "no worktrees known");
                return None;
            }
        };
        let mut worktrees = match self.catalog.known(&project) {
            Ok(listed) => folders(listed),
            Err(error) => {
                tracing::debug!(%error, project_id = %query.project_id, "no worktrees known");
                return None;
            }
        };
        if let Some(hint) = worktree_attribution::unlisted_hint(&query.paths, &worktrees)
            && let Some(relisted) = self.catalog.relist_for(&project, hint)
        {
            match relisted {
                Ok(listed) => worktrees = folders(listed),
                Err(error) => {
                    tracing::debug!(%error, project_id = %query.project_id, "worktrees not listed again");
                }
            }
        }
        worktree_attribution::latest(&query.paths, &worktrees)
    }
}

/// The folders of the worktrees still on disk.
fn folders(worktrees: Vec<ProjectWorktree>) -> Vec<PathBuf> {
    worktrees
        .into_iter()
        .filter(|worktree| !worktree.prunable)
        .map(|worktree| worktree.path)
        .collect()
}
