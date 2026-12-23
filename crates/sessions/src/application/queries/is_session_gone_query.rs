use projects::ProjectId;
use shared::SessionId;

/// Whether nothing can bring session `session_id` of `project_id` back. Not exposed to the UI:
/// other modules ask it before they drop what they keep of a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsSessionGoneQuery {
    pub session_id: SessionId,
    pub project_id: ProjectId,
}
