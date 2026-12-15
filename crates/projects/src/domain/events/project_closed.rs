use crate::domain::model::project::ProjectId;

/// A project was closed (its sessions should close with it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectClosed {
    pub project_id: ProjectId,
}
