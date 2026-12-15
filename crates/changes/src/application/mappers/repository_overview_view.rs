use serde::Serialize;

use crate::application::mappers::at_risk_file_view::AtRiskFileView;
use crate::application::mappers::worktree_changes_view::WorktreeChangesView;
use crate::domain::model::repository_overview::RepositoryOverview;

/// The changes of every worktree of a repository, and the files at risk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryOverviewView {
    /// The repository's common git dir (shared by all its worktrees).
    pub repository: String,
    pub base: String,
    /// The main worktree first, then the linked ones as git lists them.
    pub worktrees: Vec<WorktreeChangesView>,
    /// Files changed in two or more worktrees, by path.
    pub at_risk_files: Vec<AtRiskFileView>,
}

impl From<&RepositoryOverview> for RepositoryOverviewView {
    fn from(overview: &RepositoryOverview) -> Self {
        Self {
            repository: overview.repository.display().to_string(),
            base: overview.base.to_string(),
            worktrees: overview
                .worktrees
                .iter()
                .map(WorktreeChangesView::from)
                .collect(),
            at_risk_files: overview
                .at_risk_files()
                .iter()
                .map(AtRiskFileView::from)
                .collect(),
        }
    }
}
