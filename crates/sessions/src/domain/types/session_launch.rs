use std::path::PathBuf;

use providers::{LaunchMode, LaunchOptions, ProviderKind};

use shared::SessionId;

/// What starting a session's CLI needs: a new CLI session or the resume of its own, which
/// provider, where, with which provider session id and name, in a terminal of `cols` × `rows`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionLaunch {
    pub session_id: SessionId,
    pub mode: LaunchMode,
    pub provider: ProviderKind,
    /// The project root (absolute).
    pub cwd: PathBuf,
    /// New: the id the CLI's own session gets (Claude: `--session-id`); `None` when the provider
    /// chooses it itself (Codex). Resume: the id of the CLI session to resume.
    pub provider_session_id: Option<String>,
    /// Whether the app saw a conversation in it: resuming it never starts it anew.
    pub conversation_seen: bool,
    pub name: Option<String>,
    /// The CLI options it was created with (the provider's).
    pub options: LaunchOptions,
    pub cols: u16,
    pub rows: u16,
}
