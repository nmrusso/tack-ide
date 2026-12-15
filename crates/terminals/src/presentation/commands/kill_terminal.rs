use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::kill_terminal_command::KillTerminalCommand;
use crate::presentation::commands::terminal_command_error::TerminalCommandError;
use crate::wiring::TerminalHandlers;

/// Ends a terminal's process and everything it started.
// Synchronous on purpose: Tauri runs sync commands one after another on the main thread, so
// calls reach the PTY in the order the UI sent them (async commands could overtake each
// other). It only enqueues / signals, so it does not block.
#[tauri::command]
pub fn kill_terminal(
    terminals: State<'_, TerminalHandlers>,
    command: KillTerminalCommand,
) -> Result<(), TerminalCommandError> {
    terminals.kill_terminal.handle(command).report_failure()
}
