use std::sync::Arc;

use crate::application::commands::notify_subagent_request_command::NotifySubagentRequestCommand;
use crate::application::ports::subagent_attention::SubagentAttention;
use crate::application::services::pending_requests::PendingRequests;

/// Notifies the user of a subagent's request that just arrived (the session's own status does
/// not show it: a subagent never makes its session wait). Nothing for one already settled.
#[derive(Clone)]
pub struct NotifySubagentRequestHandler {
    requests: PendingRequests,
    attention: Arc<dyn SubagentAttention>,
}

impl NotifySubagentRequestHandler {
    pub(crate) fn new(requests: PendingRequests, attention: Arc<dyn SubagentAttention>) -> Self {
        Self {
            requests,
            attention,
        }
    }

    pub fn handle(&self, command: NotifySubagentRequestCommand) {
        let Some(request) = self.requests.find(command.session_id, &command.request_id) else {
            return;
        };
        if let Some(agent) = request.agent() {
            self.attention
                .ask(command.session_id, agent.label(), request.kind());
        }
    }
}
