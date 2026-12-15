use crate::domain::model::project::ProjectId;

/// The user trusted a project's folder, or took the trust back (already saved: asking about its
/// folders answers the new decision).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectTrustChanged {
    pub project_id: ProjectId,
    pub trusted: bool,
}
