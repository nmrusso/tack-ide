use crate::application::commands::forget_session_requests_command::ForgetSessionRequestsCommand;
use crate::application::services::pending_requests::PendingRequests;
use crate::domain::model::session_requests::SessionRequests;

/// The requests of a session that closed, or whose CLI no longer runs, leave the inbox; their hooks are released.
#[derive(Clone)]
pub struct ForgetSessionRequestsHandler {
    requests: PendingRequests,
}

impl ForgetSessionRequestsHandler {
    pub(crate) fn new(requests: PendingRequests) -> Self {
        Self { requests }
    }

    pub fn handle(&self, command: ForgetSessionRequestsCommand) {
        let forgotten = self
            .requests
            .update(command.session_id, SessionRequests::forget_all);
        self.requests.release(&forgotten);
    }
}
