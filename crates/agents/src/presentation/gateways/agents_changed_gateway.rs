//! Forwards every `AgentEvent` on the bus to the UI as `AgentsChangedEvent`, in order.

use shared::{EventSubscription, SharedError, Subscriber};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::agent_event::AgentEvent;
use crate::presentation::gateways::agents_changed_event::AgentsChangedEvent;

/// Runs until the bus closes. The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    events: EventSubscription<AgentEvent>,
) -> Result<Subscriber, SharedError> {
    events.spawn_subscriber("agents-changed-gateway", move |event| {
        if let Err(error) = AgentsChangedEvent::from(&event).emit(&app) {
            tracing::warn!(%error, "cannot emit AgentsChangedEvent");
        }
    })
}
