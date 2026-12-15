use shared::SessionId;

use crate::domain::types::terminal_launch::TerminalLaunch;

/// Start a process in a PTY for session `session_id`: the user's shell, or the program of
/// `launch`. Other modules start their terminals through it (a session's provider CLI, a run's
/// command); the UI sends its own form, `SpawnTerminal`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartTerminalCommand {
    /// The owning session; passed to the process as `TACK_SESSION_ID`.
    pub session_id: SessionId,
    /// Absolute directory the process starts in.
    pub cwd: String,
    pub cols: u16,
    pub rows: u16,
    /// What runs.
    pub launch: TerminalLaunch,
}
