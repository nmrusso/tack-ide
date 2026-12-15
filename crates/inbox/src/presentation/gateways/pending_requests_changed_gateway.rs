//! Forwards every `PendingRequestsChanged` on the bus to the UI (every window), in order.

use shared::{EventSubscription, SharedError, Subscriber};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::pending_requests_changed::PendingRequestsChanged;
use crate::presentation::gateways::pending_requests_changed_event::PendingRequestsChangedEvent;

/// Runs until the bus closes. The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    events: EventSubscription<PendingRequestsChanged>,
) -> Result<Subscriber, SharedError> {
    events.spawn_subscriber("inbox-pending-requests-changed-gateway", move |event| {
        if let Err(error) = PendingRequestsChangedEvent::from(&event).emit(&app) {
            tracing::warn!(%error, "cannot emit PendingRequestsChangedEvent");
        }
    })
}
