//! Forwards every `RunsChanged` on the bus to the UI as `RunsChangedEvent`.

use shared::{EventSubscription, SharedError, Subscriber};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::runs_changed::RunsChanged;
use crate::presentation::gateways::runs_changed_event::RunsChangedEvent;

/// Runs on the current Tokio runtime until the bus closes, emitting to `main_webview` only
/// (previewed pages get nothing). The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    main_webview: String,
    changes: EventSubscription<RunsChanged>,
) -> Result<Subscriber, SharedError> {
    changes.spawn_subscriber("runs: runs-changed to the UI", move |change| {
        if let Err(error) = RunsChangedEvent::from(&change).emit_to(&app, main_webview.as_str()) {
            tracing::warn!(%error, "cannot emit RunsChangedEvent");
        }
    })
}
