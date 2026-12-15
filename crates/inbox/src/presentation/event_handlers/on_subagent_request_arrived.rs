//! `PendingRequestsChanged` by a subagent's new request → `NotifySubagentRequest`, once per
//! request.

use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::notify_subagent_request_command::NotifySubagentRequestCommand;
use crate::application::handlers::notify_subagent_request_handler::NotifySubagentRequestHandler;
use crate::domain::events::pending_requests_changed::PendingRequestsChanged;

/// Runs until the bus closes.
pub(crate) fn start(
    events: EventSubscription<PendingRequestsChanged>,
    handler: NotifySubagentRequestHandler,
) -> Result<Subscriber, SharedError> {
    events.spawn_subscriber("inbox-on-subagent-request-arrived", move |changed| {
        if let Some(request) = changed.arrived_from_subagent() {
            handler.handle(NotifySubagentRequestCommand {
                session_id: changed.session_id,
                request_id: request.clone(),
            });
        }
    })
}
