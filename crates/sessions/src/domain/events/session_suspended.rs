use projects::ProjectId;

use shared::SessionId;

/// A session's project was closed: its CLI is being stopped and its tab goes away, but the
/// session stays open (not `closed_at`) and is offered for restore, like one a previous run left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionSuspended {
    pub session_id: SessionId,
    pub project_id: ProjectId,
}
