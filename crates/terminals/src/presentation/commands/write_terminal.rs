use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::write_terminal_command::WriteTerminalCommand;
use crate::presentation::commands::terminal_command_error::TerminalCommandError;
use crate::wiring::TerminalHandlers;

/// Sends input (keystrokes, pasted text) to a terminal.
// Synchronous on purpose: Tauri runs sync commands one after another on the main thread, so
// calls reach the PTY in the order the UI sent them (async commands could overtake each
// other). It only enqueues / signals, so it does not block.
#[tauri::command]
pub fn write_terminal(
    terminals: State<'_, TerminalHandlers>,
    command: WriteTerminalCommand,
) -> Result<(), TerminalCommandError> {
    terminals.write_terminal.handle(command).report_failure()
}
