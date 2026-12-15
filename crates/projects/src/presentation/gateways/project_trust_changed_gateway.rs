//! Forwards every `ProjectTrustChanged` on the bus to the UI.

use shared::{EventSubscription, SharedError, Subscriber};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::project_trust_changed::ProjectTrustChanged;
use crate::presentation::gateways::project_trust_changed_event::ProjectTrustChangedEvent;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
/// The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    changes: EventSubscription<ProjectTrustChanged>,
) -> Result<Subscriber, SharedError> {
    changes.spawn_subscriber("ui: project-trust-changed", move |change| {
        if let Err(error) = ProjectTrustChangedEvent::from(change).emit(&app) {
            tracing::warn!(%error, "cannot emit ProjectTrustChangedEvent");
        }
    })
}
