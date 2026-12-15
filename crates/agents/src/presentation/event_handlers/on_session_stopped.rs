//! A session's CLI stopped (Session module `StatusChanged` to exited, failed, interrupted, or
//! starting: a restart launches a new CLI) → `EndSessionAgents`.

use sessions::SessionEvent;
use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::end_session_agents_command::EndSessionAgentsCommand;
use crate::application::handlers::end_session_agents_handler::EndSessionAgentsHandler;

/// Runs until the bus closes.
pub(crate) fn start(
    events: EventSubscription<SessionEvent>,
    handler: EndSessionAgentsHandler,
) -> Result<Subscriber, SharedError> {
    events.spawn_subscriber("agents-on-session-stopped", move |event| {
        let SessionEvent::StatusChanged(changed) = event else {
            return;
        };
        if !changed.stopped_running() {
            return;
        }
        handler.handle(EndSessionAgentsCommand {
            session_id: changed.session_id,
        });
    })
}
