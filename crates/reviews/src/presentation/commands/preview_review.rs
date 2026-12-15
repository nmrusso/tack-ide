use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::review_preview_view::ReviewPreviewView;
use crate::application::queries::preview_review_query::PreviewReviewQuery;
use crate::presentation::commands::review_command_error::ReviewCommandError;
use crate::wiring::ReviewHandlers;

/// The message `send_review` would send now, and who it is about.
#[tauri::command]
pub async fn preview_review(
    reviews: State<'_, ReviewHandlers>,
    query: PreviewReviewQuery,
) -> Result<ReviewPreviewView, ReviewCommandError> {
    let handler = reviews.preview_review.clone();
    // Reads the database: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ReviewCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
