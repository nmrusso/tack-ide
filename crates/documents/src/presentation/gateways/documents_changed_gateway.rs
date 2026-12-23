//! Forwards every `DocumentsChanged` on the bus to the UI as `DocumentsChangedEvent`.

use shared::{EventSubscription, SharedError};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::documents_changed::DocumentsChanged;
use crate::presentation::gateways::documents_changed_event::DocumentsChangedEvent;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
/// The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    changes: EventSubscription<DocumentsChanged>,
) -> Result<(), SharedError> {
    changes.spawn_subscriber("documents.documents_changed_gateway", move |change| {
        if let Err(error) = DocumentsChangedEvent::from(change).emit(&app) {
            tracing::warn!(%error, "cannot emit DocumentsChangedEvent");
        }
    })?;
    Ok(())
}
