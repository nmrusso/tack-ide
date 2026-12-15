use projects::ProjectId;

use shared::SessionId;

/// A session was closed (its terminal is being stopped); it changes no more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionClosed {
    pub session_id: SessionId,
    pub project_id: ProjectId,
}
