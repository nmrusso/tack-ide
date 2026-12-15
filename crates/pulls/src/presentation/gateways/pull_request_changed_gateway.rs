//! Forwards every `PullRequestChanged` on the bus to the UI as `PullRequestChangedEvent`.

use shared::{EventSubscription, SharedError};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::pull_request_changed::PullRequestChanged;
use crate::presentation::gateways::pull_request_changed_event::PullRequestChangedEvent;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
/// The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    events: EventSubscription<PullRequestChanged>,
) -> Result<(), SharedError> {
    events.spawn_subscriber("pulls.pull_request_changed_gateway", move |event| {
        if let Err(error) = PullRequestChangedEvent::from(&event).emit(&app) {
            tracing::warn!(%error, "cannot emit PullRequestChangedEvent");
        }
    })?;
    Ok(())
}
