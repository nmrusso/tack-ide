//! `SessionClosed` (Session module) → `ForgetSessionAgents`.

use sessions::SessionEvent;
use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::forget_session_agents_command::ForgetSessionAgentsCommand;
use crate::application::handlers::forget_session_agents_handler::ForgetSessionAgentsHandler;

/// Runs until the bus closes.
pub(crate) fn start(
    events: EventSubscription<SessionEvent>,
    handler: ForgetSessionAgentsHandler,
) -> Result<Subscriber, SharedError> {
    events.spawn_subscriber("agents-on-session-closed", move |event| {
        if let SessionEvent::Closed(closed) = event {
            handler.handle(ForgetSessionAgentsCommand {
                session_id: closed.session_id,
            });
        }
    })
}
