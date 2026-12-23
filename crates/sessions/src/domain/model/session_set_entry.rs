use std::path::PathBuf;

use providers::{LaunchOptions, ProviderKind};

use crate::domain::model::provider_session_id::ProviderSessionId;
use crate::domain::model::session::Session;
use crate::domain::model::session_name::SessionName;
use shared::SessionId;

/// One session of a set, as it was when the set was saved: enough to bring it back in its own
/// conversation, where it ran, with the options it had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSetEntry {
    /// `None` only for a session an older app saved without one.
    pub name: Option<SessionName>,
    pub provider: ProviderKind,
    pub launch_options: LaunchOptions,
    /// Where its CLI was launched: where its conversation resumes.
    pub cwd: PathBuf,
    /// The worktree it worked in (`Session::work_worktree`), when it had moved into one: the
    /// session brought back works in it again.
    pub worktree: Option<PathBuf>,
    /// Its CLI's own session id (Claude `--resume <id>`, Codex `resume <id>`); `None` for a
    /// Codex session whose id was never found: it can only start fresh.
    pub conversation_id: Option<ProviderSessionId>,
    /// Whether the app saw a conversation in `conversation_id` (`Session::conversation_seen`).
    pub conversation_seen: bool,
    /// The id the session had when the set was saved: the key the set's layout names it by.
    pub layout_slot: String,
    /// The open session holding this entry now: the one it was saved from, then the one its last
    /// restore brought back. Closed, it is the session the next restore brings back.
    pub session_id: Option<SessionId>,
}

impl SessionSetEntry {
    /// `session` as a set keeps it.
    pub(crate) fn of(session: &Session) -> Self {
        Self {
            name: session.name().cloned(),
            provider: session.provider(),
            launch_options: session.launch_options().clone(),
            cwd: session.cwd().to_owned(),
            worktree: session.work_worktree().map(ToOwned::to_owned),
            conversation_id: session.provider_session_id().cloned(),
            conversation_seen: session.conversation_seen(),
            layout_slot: session.id().to_string(),
            session_id: Some(session.id()),
        }
    }

    /// Whether restoring it resumes its conversation; otherwise it starts a new CLI session.
    pub fn resumes_conversation(&self) -> bool {
        self.conversation_id.is_some()
    }
}
