use crate::domain::model::project::ProjectId;

/// The worktrees of a project as last listed (kept up to date by the watcher), for other
/// modules that match paths against them on every tool call. Not exposed to the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownProjectWorktreesQuery {
    pub project_id: ProjectId,
}
