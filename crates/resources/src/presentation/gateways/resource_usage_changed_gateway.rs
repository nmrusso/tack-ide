//! Forwards every `ResourceUsageSampled` on the bus to the UI as `ResourceUsageChangedEvent`.

use shared::{EventSubscription, SharedError};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::resource_usage_sampled::ResourceUsageSampled;
use crate::presentation::gateways::resource_usage_changed_event::ResourceUsageChangedEvent;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
/// The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    events: EventSubscription<ResourceUsageSampled>,
) -> Result<(), SharedError> {
    events.spawn_subscriber_with_lag(
        "resources.resource_usage_changed_gateway",
        move |event| {
            if let Err(error) = ResourceUsageChangedEvent::from(&event).emit(&app) {
                tracing::warn!(%error, "cannot emit ResourceUsageChangedEvent");
            }
        },
        // Only the latest sample matters: the next one follows.
        |skipped| tracing::debug!(skipped, "resource samples skipped on their way to the UI"),
    )?;
    Ok(())
}
