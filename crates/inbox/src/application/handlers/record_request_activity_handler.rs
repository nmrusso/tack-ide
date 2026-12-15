use std::sync::Arc;

use crate::application::commands::record_request_activity_command::RecordRequestActivityCommand;
use crate::application::ports::subagent_directory::SubagentDirectory;
use crate::application::services::pending_requests::PendingRequests;
use crate::application::services::request_activity::RequestActivity;
use crate::domain::model::pending_request::PendingRequest;

/// A session's reported activity → its pending requests: a waiting `PermissionRequest` becomes a
/// request (a subagent's with what it was asked to do); a finished tool call, an ended hook,
/// turn, subagent or session settle the requests it answers, whose hooks are then released; a
/// subagent's whose hook waited in full stays, to answer in the terminal.
/// A request whose call already finished (answered in the terminal first) is released at once.
#[derive(Clone)]
pub struct RecordRequestActivityHandler {
    requests: PendingRequests,
    agents: Arc<dyn SubagentDirectory>,
}

impl RecordRequestActivityHandler {
    pub(crate) fn new(requests: PendingRequests, agents: Arc<dyn SubagentDirectory>) -> Self {
        Self { requests, agents }
    }

    pub fn handle(&self, command: RecordRequestActivityCommand) {
        let session_id = command.activity.session_id;
        match RequestActivity::of(&command.activity) {
            RequestActivity::Asked(mut asked) => {
                if let Some(agent) = &mut asked.agent {
                    agent.description = self.agents.description(session_id, &agent.agent_id);
                }
                let request = PendingRequest::from_hook(asked);
                let reception = self
                    .requests
                    .update(session_id, |session| session.receive(request.clone()));
                if !reception.is_pending() {
                    self.requests.release(&[request]);
                }
            }
            RequestActivity::Signal(signal) => {
                let settled = self
                    .requests
                    .update(session_id, |session| session.settle(&signal));
                self.requests.release(&settled);
            }
            RequestActivity::HookClosed(hook, end) => {
                self.requests
                    .update(session_id, |session| session.hook_closed(&hook, end));
            }
            RequestActivity::Nothing => {}
        }
    }
}
