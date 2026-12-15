//! Forwards every `CatalogChanged` on the bus to the UI as `CatalogChangedEvent`.

use shared::{EventSubscription, SharedError, Subscriber};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::catalog_changed::CatalogChanged;
use crate::presentation::gateways::catalog_changed_event::CatalogChangedEvent;

/// Runs on the current Tokio runtime until the bus closes. The event must be mounted
/// (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    changes: EventSubscription<CatalogChanged>,
) -> Result<Subscriber, SharedError> {
    // A lost change costs the UI nothing but a refresh: it refetches on the next one.
    changes.spawn_subscriber("catalog: CatalogChanged to the UI", move |change| {
        if let Err(error) = CatalogChangedEvent::from(change).emit(&app) {
            tracing::warn!(%error, "cannot emit CatalogChangedEvent");
        }
    })
}
