//! Forwards every `SettingsChanged` on the bus to the UI as `SettingsChangedEvent` (each carries
//! every setting: after events lost, the next one catches the UI up).

use shared::{EventSubscription, SharedError, Subscriber};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::settings_changed::SettingsChanged;
use crate::presentation::gateways::settings_changed_event::SettingsChangedEvent;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
/// The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    changes: EventSubscription<SettingsChanged>,
) -> Result<Subscriber, SharedError> {
    changes.spawn_subscriber("ui: settings-changed", move |change| {
        if let Err(error) = SettingsChangedEvent::from(&change).emit(&app) {
            tracing::warn!(%error, "cannot emit SettingsChangedEvent");
        }
    })
}
