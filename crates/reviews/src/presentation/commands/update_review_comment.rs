use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::update_review_comment_command::UpdateReviewCommentCommand;
use crate::application::mappers::review_comment_view::ReviewCommentView;
use crate::presentation::commands::review_command_error::ReviewCommandError;
use crate::wiring::ReviewHandlers;

/// Changes what an unsent review comment says.
#[tauri::command]
pub async fn update_review_comment(
    reviews: State<'_, ReviewHandlers>,
    command: UpdateReviewCommentCommand,
) -> Result<ReviewCommentView, ReviewCommandError> {
    let handler = reviews.update_review_comment.clone();
    // Writes the database: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ReviewCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
