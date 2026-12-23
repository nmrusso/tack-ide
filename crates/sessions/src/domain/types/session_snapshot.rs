use std::path::PathBuf;

use projects::ProjectId;
use providers::{LaunchOptions, ProviderKind};
use shared::Timestamp;

use crate::domain::model::provider_session_id::ProviderSessionId;
use crate::domain::model::session_name::SessionName;
use crate::domain::types::session_status::SessionStatus;
use shared::SessionId;

/// What is kept of a session between runs of the app (TECHNICAL.md §6 `sessions`): everything
/// but its terminal, which belongs to the run that started it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSnapshot {
    pub id: SessionId,
    pub project_id: ProjectId,
    pub provider: ProviderKind,
    pub name: Option<SessionName>,
    pub cwd: PathBuf,
    pub provider_session_id: Option<ProviderSessionId>,
    /// Whether the app saw a conversation in `provider_session_id` (`Session::conversation_seen`).
    pub conversation_seen: bool,
    pub launch_options: LaunchOptions,
    /// The status it had when it was last saved.
    pub status: SessionStatus,
    pub tab_order: u32,
    pub created_at: Timestamp,
    pub last_active_at: Timestamp,
    /// Set only when the user closed it.
    pub closed_at: Option<Timestamp>,
    /// The worktree it works in (`Session::work_worktree`); `None` once closed.
    pub work_worktree: Option<PathBuf>,
}
