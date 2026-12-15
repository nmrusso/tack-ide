use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::send_review_command::SendReviewCommand;
use crate::application::mappers::review_sent_view::ReviewSentView;
use crate::presentation::commands::review_command_error::ReviewCommandError;
use crate::wiring::ReviewHandlers;

/// Sends the unsent comments of a session on a worktree as one message to the session (a
/// subagent's review goes through its parent session) and marks them sent; `delivery` says
/// whether its CLI queued it.
#[tauri::command]
pub async fn send_review(
    reviews: State<'_, ReviewHandlers>,
    command: SendReviewCommand,
) -> Result<ReviewSentView, ReviewCommandError> {
    let handler = reviews.send_review.clone();
    // Writes to the session's terminal and the database: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ReviewCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
