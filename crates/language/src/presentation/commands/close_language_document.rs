use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::close_language_document_command::CloseLanguageDocumentCommand;
use crate::presentation::commands::language_command_error::LanguageCommandError;
use crate::wiring::LanguageHandlers;

/// The editor closed a document. After the server's last one, it stops once the grace period
/// passes without a document being opened again. Closing on a server that is gone does nothing.
#[tauri::command]
pub fn close_language_document(
    language: State<'_, LanguageHandlers>,
    command: CloseLanguageDocumentCommand,
) -> Result<(), LanguageCommandError> {
    language
        .close_language_document
        .handle(command)
        .report_failure()
}
