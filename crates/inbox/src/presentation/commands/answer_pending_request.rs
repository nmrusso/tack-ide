use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::answer_pending_request_command::AnswerPendingRequestCommand;
use crate::presentation::commands::inbox_command_error::InboxCommandError;
use crate::wiring::InboxHandlers;

/// Answers a pending request: allow (once or always), deny with a message, or a question's
/// answers. The request leaves the inbox in every window (`pendingRequestsChanged`).
#[tauri::command]
pub async fn answer_pending_request(
    inbox: State<'_, InboxHandlers>,
    command: AnswerPendingRequestCommand,
) -> Result<(), InboxCommandError> {
    let handler = inbox.answer_pending_request.clone();
    // The answer is written to the hook's socket: off the async workers.
    shared::run_blocking(move || Ok::<_, InboxCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
