//! Forwards every `PreviewEvent` on the bus to the UI as its typed event. Only the app's own
//! window gets them (`emit_to` the main webview): a previewed page cannot listen anyway.

use shared::{EventSubscription, SharedError, Subscriber};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::preview_event::PreviewEvent;
use crate::presentation::gateways::preview_key_pressed_event::PreviewKeyPressedEvent;
use crate::presentation::gateways::preview_navigated_event::PreviewNavigatedEvent;
use crate::presentation::gateways::preview_picked_event::PreviewPickedEvent;

/// Runs on the current Tokio runtime until the bus closes. The events must be mounted
/// (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    main_webview: String,
    events: EventSubscription<PreviewEvent>,
) -> Result<Subscriber, SharedError> {
    events.spawn_subscriber("runs: preview events to the UI", move |event| {
        let target = main_webview.as_str();
        let emitted = match &event {
            PreviewEvent::Navigated(navigated) => {
                PreviewNavigatedEvent::from(navigated).emit_to(&app, target)
            }
            PreviewEvent::Picked(picked) => PreviewPickedEvent::from(picked).emit_to(&app, target),
            PreviewEvent::KeyPressed(pressed) => {
                PreviewKeyPressedEvent::from(pressed).emit_to(&app, target)
            }
        };
        if let Err(error) = emitted {
            tracing::warn!(%error, "cannot emit a preview event");
        }
    })
}
