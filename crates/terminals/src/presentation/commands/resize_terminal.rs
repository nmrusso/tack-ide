use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::resize_terminal_command::ResizeTerminalCommand;
use crate::presentation::commands::terminal_command_error::TerminalCommandError;
use crate::wiring::TerminalHandlers;

/// Gives a terminal's PTY its new grid size (cols × rows).
// Synchronous on purpose: Tauri runs sync commands one after another on the main thread, so
// calls reach the PTY in the order the UI sent them (async commands could overtake each
// other). It only enqueues / signals, so it does not block.
#[tauri::command]
pub fn resize_terminal(
    terminals: State<'_, TerminalHandlers>,
    command: ResizeTerminalCommand,
) -> Result<(), TerminalCommandError> {
    terminals.resize_terminal.handle(command).report_failure()
}
