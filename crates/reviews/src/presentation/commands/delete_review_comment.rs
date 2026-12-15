use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::delete_review_comment_command::DeleteReviewCommentCommand;
use crate::presentation::commands::review_command_error::ReviewCommandError;
use crate::wiring::ReviewHandlers;

/// Removes a review comment.
#[tauri::command]
pub async fn delete_review_comment(
    reviews: State<'_, ReviewHandlers>,
    command: DeleteReviewCommentCommand,
) -> Result<(), ReviewCommandError> {
    let handler = reviews.delete_review_comment.clone();
    // Writes the database: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ReviewCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
