//! Forwards every `AssistProgressed` on the bus to the UI as `AssistProgressEvent`.

use shared::{EventSubscription, SharedError};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::assist_progressed::AssistProgressed;
use crate::presentation::gateways::assist_progress_event::AssistProgressEvent;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
/// The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    events: EventSubscription<AssistProgressed>,
) -> Result<(), SharedError> {
    events.spawn_subscriber("assist.assist_progress_gateway", move |event| {
        if let Err(error) = AssistProgressEvent::from(&event).emit(&app) {
            tracing::warn!(%error, "cannot emit AssistProgressEvent");
        }
    })?;
    Ok(())
}
