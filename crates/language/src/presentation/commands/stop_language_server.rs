use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::stop_language_server_command::StopLanguageServerCommand;
use crate::presentation::commands::language_command_error::LanguageCommandError;
use crate::wiring::LanguageHandlers;

/// Stops a language server (`shutdown` + `exit`, then its process is ended); its channel gets
/// `exited` (or `killed`).
#[tauri::command]
pub fn stop_language_server(
    language: State<'_, LanguageHandlers>,
    command: StopLanguageServerCommand,
) -> Result<(), LanguageCommandError> {
    language
        .stop_language_server
        .handle(command)
        .report_failure()
}
