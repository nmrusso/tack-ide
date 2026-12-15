//! Forwards every `SessionEvent` on the bus to the UI as `SessionChangedEvent`, in order (a
//! project's session sets changing as `SessionSetsChangedEvent`). A move (`LocationChanged`) is
//! sent with the session's location from `SessionLocation` (it asks git for the branch; later
//! events wait for it). Events lost on the way: `Resync`.

use shared::{EventSubscription, SharedError};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::application::handlers::session_location_handler::SessionLocationHandler;
use crate::application::queries::session_location_query::SessionLocationQuery;
use crate::domain::events::session_event::SessionEvent;
use crate::presentation::gateways::session_changed_event::SessionChangedEvent;
use crate::presentation::gateways::session_sets_changed_event::SessionSetsChangedEvent;

/// Runs on the blocking pool until the bus closes. The event must be mounted
/// (`Builder::mount_events`) first; call inside the app's async runtime.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    events: EventSubscription<SessionEvent>,
    location: SessionLocationHandler,
) -> Result<(), SharedError> {
    let lagged_app = app.clone();
    events.spawn_subscriber_with_lag(
        "sessions.session-changed-gateway",
        move |event| forward(&app, &location, event),
        move |skipped| {
            tracing::warn!(
                skipped,
                "session events lost on their way to the UI; it resyncs"
            );
            emit(&lagged_app, SessionChangedEvent::Resync);
        },
    )?;
    Ok(())
}

fn forward<R: Runtime>(app: &AppHandle<R>, location: &SessionLocationHandler, event: SessionEvent) {
    match event {
        SessionEvent::LocationChanged(moved) => {
            let session_id = moved.session_id.to_string();
            let query = SessionLocationQuery {
                session_id: session_id.clone(),
            };
            match location.handle(query) {
                Ok(located) => emit(
                    app,
                    SessionChangedEvent::location_changed(session_id, located),
                ),
                Err(error) => tracing::debug!(%error, "a moved session is gone"),
            }
        }
        SessionEvent::SetsChanged(changed) => {
            if let Err(error) = SessionSetsChangedEvent::from(changed).emit(app) {
                tracing::warn!(%error, "cannot emit SessionSetsChangedEvent");
            }
        }
        event => {
            if let Some(changed) = SessionChangedEvent::of(event) {
                emit(app, changed);
            }
        }
    }
}

fn emit<R: Runtime>(app: &AppHandle<R>, changed: SessionChangedEvent) {
    if let Err(error) = changed.emit(app) {
        tracing::warn!(%error, "cannot emit SessionChangedEvent");
    }
}
