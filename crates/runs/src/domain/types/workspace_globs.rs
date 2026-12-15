use crate::domain::model::workspace_glob::WorkspaceGlob;

/// The package folders a JavaScript monorepo declares, as globs relative to its root
/// (`apps/*`, `services/**`): the ones it includes and the ones it excludes (`!…`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorkspaceGlobs {
    pub include: Vec<WorkspaceGlob>,
    pub exclude: Vec<WorkspaceGlob>,
}
