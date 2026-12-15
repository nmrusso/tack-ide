//! Forwards every `ChangesUpdated` on the bus to the UI as `ChangesUpdatedEvent`.

use shared::{EventSubscription, SharedError, Subscriber};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::changes_updated::ChangesUpdated;
use crate::presentation::gateways::changes_updated_event::ChangesUpdatedEvent;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
/// The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    updates: EventSubscription<ChangesUpdated>,
) -> Result<Subscriber, SharedError> {
    updates.spawn_subscriber("ui: changes-updated", move |update| {
        if let Err(error) = ChangesUpdatedEvent::from(update).emit(&app) {
            tracing::warn!(%error, "cannot emit ChangesUpdatedEvent");
        }
    })
}
