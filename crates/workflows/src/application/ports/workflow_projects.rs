use std::path::{Path, PathBuf};

/// Port: the open projects, as the Project module knows them (the app-stored workflow is per
/// project; a request is about a working tree).
pub trait WorkflowProjects: Send + Sync {
    /// The root folder of the open project `project_id`; `None` when no open project has it.
    fn root_of(&self, project_id: &str) -> Option<PathBuf>;

    /// The open project a working tree belongs to: its root, one of its repository's worktrees,
    /// or a folder inside either. `None` when it is no open project's.
    fn project_of(&self, root: &Path) -> Option<String>;
}
