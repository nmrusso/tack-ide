//! Forwards every `ArtifactsChanged` on the bus to the UI as `ArtifactsChangedEvent`.

use shared::{EventSubscription, SharedError, Subscriber};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::artifacts_changed::ArtifactsChanged;
use crate::presentation::gateways::artifacts_changed_event::ArtifactsChangedEvent;

/// Runs on the current Tokio runtime until the bus closes. The event must be mounted
/// (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    changes: EventSubscription<ArtifactsChanged>,
) -> Result<Subscriber, SharedError> {
    // A lost change costs the UI nothing but a refresh: it refetches on the next one.
    changes.spawn_subscriber("workflows: ArtifactsChanged to the UI", move |change| {
        if let Err(error) = ArtifactsChangedEvent::from(change).emit(&app) {
            tracing::warn!(%error, "cannot emit ArtifactsChangedEvent");
        }
    })
}
