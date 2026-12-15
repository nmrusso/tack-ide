//! `AgentStalled` of a subagent that went silent → `NotifySilentAgent`.

use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::notify_silent_agent_command::NotifySilentAgentCommand;
use crate::application::handlers::notify_silent_agent_handler::NotifySilentAgentHandler;
use crate::domain::events::agent_event::AgentEvent;

/// Runs until the bus closes.
pub(crate) fn start(
    events: EventSubscription<AgentEvent>,
    handler: NotifySilentAgentHandler,
) -> Result<Subscriber, SharedError> {
    events.spawn_subscriber("agents-on-agent-went-silent", move |event| {
        if event.is_silence() {
            handler.handle(NotifySilentAgentCommand {
                run: event.run().clone(),
            });
        }
    })
}
