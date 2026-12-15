use crate::domain::model::project::ProjectId;
use crate::domain::model::project_root::ProjectRoot;

/// A project was opened: a new one, or a closed one opened again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectOpened {
    pub project_id: ProjectId,
    pub root: ProjectRoot,
    pub name: String,
}
