use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::open_language_document_command::OpenLanguageDocumentCommand;
use crate::application::mappers::ensured_language_server_view::EnsuredLanguageServerView;
use crate::presentation::commands::language_command_error::LanguageCommandError;
use crate::wiring::LanguageHandlers;

/// The editor opened a document: makes sure the language server for `languageId` runs in
/// `root` (one per root and server; started only if needed) and registers `path` on it. The
/// server lives while it has open documents. A missing server comes back as `notInstalled`
/// with its install command (nothing is installed). Connect to the returned server with
/// `connectLanguageServer`.
#[tauri::command]
pub async fn open_language_document(
    language: State<'_, LanguageHandlers>,
    command: OpenLanguageDocumentCommand,
) -> Result<EnsuredLanguageServerView, LanguageCommandError> {
    let handler = language.open_language_document.clone();
    // Looking the program up and fork/exec block: keep them off the async workers.
    shared::run_blocking(move || Ok::<_, LanguageCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
