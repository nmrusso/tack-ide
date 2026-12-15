//! `ChangesUpdated` (the Changes module) → `ReanchorReviewComments` for its worktree, on the
//! blocking pool (it reads files). Updates lost (this subscriber fell behind) are logged; the
//! next one re-anchors that worktree again.

use changes::ChangesUpdated;
use shared::{EventSubscription, SharedError};

use crate::application::commands::reanchor_review_comments_command::ReanchorReviewCommentsCommand;
use crate::application::handlers::reanchor_review_comments_handler::ReanchorReviewCommentsHandler;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    updates: EventSubscription<ChangesUpdated>,
    reanchor: ReanchorReviewCommentsHandler,
) -> Result<(), SharedError> {
    updates.spawn_subscriber("reviews.on_changes_updated", move |update| {
        let command = ReanchorReviewCommentsCommand {
            worktree: update.root,
        };
        if let Err(error) = reanchor.handle(command) {
            tracing::warn!(%error, "review comments not re-anchored");
        }
    })?;
    Ok(())
}
