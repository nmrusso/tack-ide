//! Forwards every `FilesChanged` on the bus to the UI as `FilesChangedEvent`.

use shared::{EventSubscription, SharedError, Subscriber};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::files_changed::FilesChanged;
use crate::presentation::gateways::files_changed_event::FilesChangedEvent;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
/// The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    changes: EventSubscription<FilesChanged>,
) -> Result<Subscriber, SharedError> {
    changes.spawn_subscriber("ui: files-changed", move |change| {
        if let Err(error) = FilesChangedEvent::from(change).emit(&app) {
            tracing::warn!(%error, "cannot emit FilesChangedEvent");
        }
    })
}
