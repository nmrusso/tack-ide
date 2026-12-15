use serde::Deserialize;
use shared::SessionId;

use crate::application::commands::start_terminal_command::StartTerminalCommand;
use crate::domain::types::terminal_error::TerminalError;
use crate::domain::types::terminal_launch::TerminalLaunch;

/// Start a process in a PTY for a session: the user's shell, or the program of `launch`.
// The UI's form of `StartTerminal` (the doc above is the generated binding's): the session id as
// text, and never a `launch` — a terminal the UI starts always runs the user's shell.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SpawnTerminalCommand {
    /// The owning session's id (UUID); passed to the process as `TACK_SESSION_ID`.
    pub session_id: String,
    /// Absolute directory the process starts in.
    pub cwd: String,
    pub cols: u16,
    pub rows: u16,
}

/// The UI's terminal runs the default shell. Fails with `InvalidId`.
impl TryFrom<SpawnTerminalCommand> for StartTerminalCommand {
    type Error = TerminalError;

    fn try_from(command: SpawnTerminalCommand) -> Result<Self, Self::Error> {
        Ok(Self {
            session_id: SessionId::parse(&command.session_id)
                .map_err(|_| TerminalError::InvalidId(command.session_id))?,
            cwd: command.cwd,
            cols: command.cols,
            rows: command.rows,
            launch: TerminalLaunch::DefaultShell,
        })
    }
}
