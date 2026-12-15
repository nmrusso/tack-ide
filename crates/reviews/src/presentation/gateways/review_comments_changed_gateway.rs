//! Forwards every `ReviewCommentsChanged` on the bus to the UI as `ReviewCommentsChangedEvent`.

use shared::{EventSubscription, SharedError};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::review_comments_changed::ReviewCommentsChanged;
use crate::presentation::gateways::review_comments_changed_event::ReviewCommentsChangedEvent;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
/// The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    changes: EventSubscription<ReviewCommentsChanged>,
) -> Result<(), SharedError> {
    changes.spawn_subscriber("reviews.review_comments_changed_gateway", move |change| {
        if let Err(error) = ReviewCommentsChangedEvent::from(change).emit(&app) {
            tracing::warn!(%error, "cannot emit ReviewCommentsChangedEvent");
        }
    })?;
    Ok(())
}
