use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::send_to_language_server_command::SendToLanguageServerCommand;
use crate::presentation::commands::language_command_error::LanguageCommandError;
use crate::wiring::LanguageHandlers;

/// Sends one JSON-RPC message (body only) from the editor to a language server.
// Synchronous on purpose: Tauri runs sync commands one after another on the main thread, so
// messages reach the server in the order the editor sent them. It only enqueues.
#[tauri::command]
pub fn send_to_language_server(
    language: State<'_, LanguageHandlers>,
    command: SendToLanguageServerCommand,
) -> Result<(), LanguageCommandError> {
    language
        .send_to_language_server
        .handle(command)
        .report_failure()
}
