use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::add_review_comment_command::AddReviewCommentCommand;
use crate::application::mappers::review_comment_view::ReviewCommentView;
use crate::presentation::commands::review_command_error::ReviewCommandError;
use crate::wiring::ReviewHandlers;

/// Comments lines of a diff (a draft, kept across restarts).
#[tauri::command]
pub async fn add_review_comment(
    reviews: State<'_, ReviewHandlers>,
    command: AddReviewCommentCommand,
) -> Result<ReviewCommentView, ReviewCommandError> {
    let handler = reviews.add_review_comment.clone();
    // Writes the database: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ReviewCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
