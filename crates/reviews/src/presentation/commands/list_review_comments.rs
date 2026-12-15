use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::review_comment_view::ReviewCommentView;
use crate::application::queries::list_review_comments_query::ListReviewCommentsQuery;
use crate::presentation::commands::review_command_error::ReviewCommandError;
use crate::wiring::ReviewHandlers;

/// Every review comment a session has on a worktree (draft, outdated, sent), oldest first.
#[tauri::command]
pub async fn list_review_comments(
    reviews: State<'_, ReviewHandlers>,
    query: ListReviewCommentsQuery,
) -> Result<Vec<ReviewCommentView>, ReviewCommandError> {
    let handler = reviews.list_review_comments.clone();
    // Reads the database: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ReviewCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
