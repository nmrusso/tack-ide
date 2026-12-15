use crate::application::commands::answer_pending_request_command::AnswerPendingRequestCommand;
use crate::application::services::pending_requests::PendingRequests;
use crate::application::validations::ids::session_id;
use crate::domain::model::pending_request_id::PendingRequestId;
use crate::domain::types::inbox_error::InboxError;
use crate::domain::types::request_answer::RequestAnswer;

/// Answers a pending request from the app: the request decides what the answer sends to Claude
/// (`PendingRequest::decide`), it leaves the inbox and the decision goes to its waiting hook.
/// Never twice: an answered or settled request is `RequestNotFound`; one whose hook stopped
/// waiting meanwhile (answered in the terminal) is `RequestGone` and leaves the inbox too.
#[derive(Clone)]
pub struct AnswerPendingRequestHandler {
    requests: PendingRequests,
}

impl AnswerPendingRequestHandler {
    pub(crate) fn new(requests: PendingRequests) -> Self {
        Self { requests }
    }

    pub fn handle(&self, command: AnswerPendingRequestCommand) -> Result<(), InboxError> {
        let session_id = session_id(&command.session_id)?;
        let id = PendingRequestId::from_text(&command.request_id);
        let answer = RequestAnswer::from(command.answer);
        let (request, decision) = self
            .requests
            .update(session_id, |session| session.answer(&id, &answer))?;
        self.requests.send(&request, &decision)
    }
}
