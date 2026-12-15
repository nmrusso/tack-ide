use std::collections::VecDeque;

use providers::{HookRequestId, HookWaitEnd, PermissionDecision};
use shared::{SessionId, Timestamp};

use crate::domain::model::pending_request::PendingRequest;
use crate::domain::model::pending_request_id::PendingRequestId;
use crate::domain::types::finished_tool_call::FinishedToolCall;
use crate::domain::types::inbox_error::InboxError;
use crate::domain::types::request_answer::RequestAnswer;
use crate::domain::types::request_reception::RequestReception;
use crate::domain::types::request_signal::RequestSignal;
use crate::domain::types::waiting_subagent::WaitingSubagent;

/// The pending requests of one session, oldest first, and the tool calls that finished lately.
///
/// Hooks run as separate processes, so a call's `PostToolUse` can reach the app before the
/// `PermissionRequest` asked for it (the user answered in the terminal at once): a request whose
/// call is remembered finished after the request fired is not taken. A request is taken once
/// (by id); an `OpenSession` item at most once per session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRequests {
    session_id: SessionId,
    requests: Vec<PendingRequest>,
    finished: VecDeque<FinishedToolCall>,
}

impl SessionRequests {
    /// How many finished tool calls are remembered.
    pub const FINISHED_MEMORY: usize = 32;

    pub fn new(session_id: SessionId) -> Self {
        Self {
            session_id,
            requests: Vec::new(),
            finished: VecDeque::new(),
        }
    }

    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    /// Its pending requests, oldest first.
    pub fn requests(&self) -> &[PendingRequest] {
        &self.requests
    }

    /// The subagents with a pending request, each once, since its oldest.
    pub fn waiting_subagents(&self) -> Vec<WaitingSubagent> {
        let mut waiting: Vec<WaitingSubagent> = Vec::new();
        for request in &self.requests {
            if let Some(agent) = request.agent()
                && waiting.iter().all(|known| known.agent_id != agent.agent_id)
            {
                waiting.push(WaitingSubagent {
                    agent_id: agent.agent_id.clone(),
                    since: request.received_at(),
                });
            }
        }
        waiting
    }

    pub fn is_empty(&self) -> bool {
        self.requests.is_empty() && self.finished.is_empty()
    }

    /// Takes `request`, unless it is already pending or its call already finished.
    pub fn receive(&mut self, request: PendingRequest) -> RequestReception {
        if self.requests.iter().any(|known| known.id() == request.id()) {
            return RequestReception::AlreadyPending;
        }
        if self.finished.iter().any(|call| {
            request.asked_for(call)
                && matches!((call.fired, request.fired()), (Some(done), Some(asked)) if done > asked)
        }) {
            return RequestReception::AlreadyAnswered;
        }
        self.requests.push(request);
        RequestReception::Taken
    }

    /// Notes that the session waits in its terminal (an `OpenSession` item); `false` when it
    /// was already noted (nothing changed).
    pub fn wait_in_terminal(&mut self, at: Timestamp) -> bool {
        self.receive(PendingRequest::open_session(self.session_id, at))
            .is_taken()
    }

    /// Removes and returns the requests `signal` settles (none: nothing changed); a finished
    /// call is remembered.
    pub fn settle(&mut self, signal: &RequestSignal) -> Vec<PendingRequest> {
        if let RequestSignal::ToolFinished(call) = signal {
            if self.finished.len() == Self::FINISHED_MEMORY {
                self.finished.pop_front();
            }
            self.finished.push_back(call.clone());
        }
        let (settled, pending) = std::mem::take(&mut self.requests)
            .into_iter()
            .partition(|request| request.is_settled_by(signal));
        self.requests = pending;
        settled
    }

    /// The hook of a request ended without the app's decision. A subagent's whose wait ran out is
    /// still asked, in the terminal (Claude shows the prompt it held back); any other is
    /// settled: the user answered with Esc, the turn was interrupted or the CLI exited, and the
    /// main agent's prompt was on screen all along. `false`: no request of that hook.
    pub fn hook_closed(&mut self, hook: &HookRequestId, end: HookWaitEnd) -> bool {
        let Some(index) = self
            .requests
            .iter()
            .position(|request| request.hook() == Some(hook))
        else {
            return false;
        };
        let request = &mut self.requests[index];
        if !request.is_from_main_agent() && end == HookWaitEnd::RanOut {
            request.ask_in_terminal();
        } else {
            self.requests.remove(index);
        }
        true
    }

    /// Answers request `id`: the decision for Claude, and the request, no longer pending.
    /// Nothing changes when the request does not take that answer (an error).
    pub fn answer(
        &mut self,
        id: &PendingRequestId,
        answer: &RequestAnswer,
    ) -> Result<(PendingRequest, PermissionDecision), InboxError> {
        let index = self
            .requests
            .iter()
            .position(|request| request.id() == id)
            .ok_or_else(|| InboxError::RequestNotFound(id.clone()))?;
        let decision = self.requests[index].decide(answer)?;
        Ok((self.requests.remove(index), decision))
    }

    /// Removes and returns every request (the session closed or its CLI stopped; none: nothing changed).
    pub fn forget_all(&mut self) -> Vec<PendingRequest> {
        self.finished.clear();
        std::mem::take(&mut self.requests)
    }
}

#[cfg(test)]
mod tests {
    use providers::HookStamp;
    use serde_json::{Value, json};

    use super::*;
    use crate::domain::model::pending_request::HookRequest;
    use crate::domain::types::request_kind::RequestKind;
    use crate::domain::types::requesting_agent::RequestingAgent;

    fn session() -> SessionId {
        SessionId::parse("0190aaaa-0000-7000-8000-000000000001").expect("id")
    }

    fn stamp(millis: i64) -> HookStamp {
        HookStamp {
            fired_at: Timestamp::from_millis(millis),
            seq: 0,
        }
    }

    fn bash(id: &str, command: &str, fired: i64) -> PendingRequest {
        PendingRequest::from_hook(HookRequest {
            session_id: session(),
            hook: HookRequestId::parse(id).expect("id"),
            agent: None,
            tool_name: "Bash".to_owned(),
            tool_input: json!({ "command": command }),
            suggestions: Vec::new(),
            cwd: None,
            received_at: Timestamp::from_millis(fired),
            fired: Some(stamp(fired)),
        })
    }

    /// `bash`, asked by subagent `agent`.
    fn by(id: &str, command: &str, fired: i64, agent: &str) -> PendingRequest {
        PendingRequest::from_hook(HookRequest {
            session_id: session(),
            hook: hook(id),
            agent: Some(RequestingAgent {
                agent_id: agent.to_owned(),
                agent_type: None,
                description: None,
            }),
            tool_name: "Bash".to_owned(),
            tool_input: json!({ "command": command }),
            suggestions: Vec::new(),
            cwd: None,
            received_at: Timestamp::from_millis(fired),
            fired: Some(stamp(fired)),
        })
    }

    fn hook(id: &str) -> HookRequestId {
        HookRequestId::parse(id).expect("id")
    }

    fn ran(command: &str, fired: i64) -> RequestSignal {
        RequestSignal::ToolFinished(FinishedToolCall {
            agent_id: None,
            tool_name: "Bash".to_owned(),
            tool_input: json!({ "command": command }),
            fired: Some(stamp(fired)),
        })
    }

    fn ids(requests: &[PendingRequest]) -> Vec<&str> {
        requests
            .iter()
            .map(|request| request.id().as_str())
            .collect()
    }

    #[test]
    fn requests_are_kept_oldest_first_and_taken_once() {
        let mut session = SessionRequests::new(session());

        assert_eq!(
            session.receive(bash("r-1", "ls", 1_000)),
            RequestReception::Taken
        );
        assert_eq!(
            session.receive(bash("r-2", "pwd", 1_001)),
            RequestReception::Taken
        );
        assert_eq!(
            session.receive(bash("r-1", "ls", 1_000)),
            RequestReception::AlreadyPending,
            "a duplicate"
        );

        assert_eq!(ids(session.requests()), ["r-1", "r-2"]);
    }

    #[test]
    fn the_call_finishing_settles_its_request() {
        let mut session = SessionRequests::new(session());
        session.receive(bash("r-1", "ls", 1_000));
        session.receive(bash("r-2", "pwd", 1_001));

        let settled = session.settle(&ran("ls", 1_500));

        assert_eq!(ids(&settled), ["r-1"]);
        assert_eq!(ids(session.requests()), ["r-2"]);
    }

    #[test]
    fn a_request_arriving_after_its_call_finished_is_not_taken() {
        let mut session = SessionRequests::new(session());
        session.settle(&ran("ls", 1_500));

        assert_eq!(
            session.receive(bash("r-1", "ls", 1_000)),
            RequestReception::AlreadyAnswered
        );
        assert_eq!(
            session.receive(bash("r-2", "ls", 2_000)),
            RequestReception::Taken,
            "the same command asked again later"
        );
        assert_eq!(ids(session.requests()), ["r-2"]);
    }

    #[test]
    fn only_recent_calls_are_remembered() {
        let mut session = SessionRequests::new(session());
        session.settle(&ran("ls", 1_500));
        for n in 0..SessionRequests::FINISHED_MEMORY {
            session.settle(&ran(&format!("echo {n}"), 1_600));
        }

        assert!(session.receive(bash("r-1", "ls", 1_000)).is_taken());
    }

    #[test]
    fn answering_removes_the_request_and_gives_the_decision() {
        let mut session = SessionRequests::new(session());
        session.receive(bash("r-1", "ls", 1_000));

        let (answered, decision) = session
            .answer(&PendingRequestId::from_text("r-1"), &RequestAnswer::Allow)
            .expect("answered");

        assert_eq!(answered.id().as_str(), "r-1");
        assert!(matches!(decision, PermissionDecision::Allow { .. }));
        assert!(session.requests().is_empty());
        let again = session.answer(&PendingRequestId::from_text("r-1"), &RequestAnswer::Allow);
        assert!(
            matches!(&again, Err(InboxError::RequestNotFound(id)) if id.as_str() == "r-1"),
            "never answered twice: {again:?}"
        );
    }

    #[test]
    fn an_answer_that_does_not_fit_keeps_the_request() {
        let mut session = SessionRequests::new(session());
        session.receive(bash("r-1", "ls", 1_000));

        let wrong = session.answer(
            &PendingRequestId::from_text("r-1"),
            &RequestAnswer::AllowAlways { suggestion: 3 },
        );

        assert!(matches!(wrong, Err(InboxError::InvalidAnswer(_))));
        assert_eq!(ids(session.requests()), ["r-1"]);
    }

    #[test]
    fn a_session_waiting_in_its_terminal_is_one_item_until_it_stops_waiting() {
        let mut session = SessionRequests::new(session());

        assert!(session.wait_in_terminal(Timestamp::from_millis(1)));
        assert!(!session.wait_in_terminal(Timestamp::from_millis(2)));
        assert_eq!(session.requests()[0].kind(), RequestKind::OpenSession);
        assert_eq!(session.requests()[0].tool_input(), &Value::Null);

        assert_eq!(session.settle(&RequestSignal::StoppedWaiting).len(), 1);
        assert!(session.is_empty());
    }

    #[test]
    fn a_subagent_waits_once_since_its_oldest_request_until_the_last_is_settled() {
        let waiting = |session: &SessionRequests| -> Vec<(String, i64)> {
            session
                .waiting_subagents()
                .into_iter()
                .map(|agent| (agent.agent_id, agent.since.as_millis()))
                .collect()
        };
        let mut session = SessionRequests::new(session());
        session.receive(bash("main", "ls", 1));
        assert!(
            waiting(&session).is_empty(),
            "the main agent is no subagent"
        );
        session.receive(by("r-1", "ls", 10, "a1"));
        session.receive(by("r-2", "pwd", 20, "a1"));
        session.receive(by("r-3", "pwd", 30, "a2"));
        assert_eq!(
            waiting(&session),
            [("a1".to_owned(), 10), ("a2".to_owned(), 30)]
        );

        assert!(session.hook_closed(&hook("r-1"), HookWaitEnd::Cut));
        assert_eq!(
            waiting(&session),
            [("a1".to_owned(), 20), ("a2".to_owned(), 30)]
        );
        assert!(session.hook_closed(&hook("r-2"), HookWaitEnd::Cut));
        assert_eq!(waiting(&session), [("a2".to_owned(), 30)]);
    }

    /// A subagent's request, waited for in full: its hook ended.
    fn asked_in_terminal() -> SessionRequests {
        let mut session = SessionRequests::new(session());
        session.receive(by("r-1", "ls", 1_000, "a1"));
        assert!(session.hook_closed(&hook("r-1"), HookWaitEnd::RanOut));
        session
    }

    #[test]
    fn a_subagents_request_waited_for_in_full_is_still_asked_in_the_terminal() {
        let mut session = asked_in_terminal();

        assert_eq!(ids(session.requests()), ["r-1"]);
        assert_eq!(session.requests()[0].kind(), RequestKind::OpenSession);
        assert_eq!(session.requests()[0].tool_name(), Some("Bash"));
        assert_eq!(session.requests()[0].hook(), None);
        assert_eq!(session.waiting_subagents().len(), 1);
        let answer = session.answer(&PendingRequestId::from_text("r-1"), &RequestAnswer::Allow);
        assert!(
            matches!(answer, Err(InboxError::AnswerNotSupported(_))),
            "only the terminal takes its answer: {answer:?}"
        );
    }

    #[test]
    fn a_hook_killed_before_its_wait_ends_or_of_the_main_agent_settles_its_request() {
        let mut session = SessionRequests::new(session());
        session.receive(by("r-1", "ls", 1_000, "a1"));
        session.receive(bash("r-2", "pwd", 1_000));

        assert!(!session.hook_closed(&hook("r-9"), HookWaitEnd::RanOut));
        assert!(session.hook_closed(&hook("r-1"), HookWaitEnd::Cut));
        assert_eq!(ids(session.requests()), ["r-2"]);
        assert!(session.hook_closed(&hook("r-2"), HookWaitEnd::RanOut));
        assert!(session.requests().is_empty());
    }

    #[test]
    fn a_request_asked_in_the_terminal_ends_when_its_subagent_goes_on_or_ends() {
        let started = |agent: Option<&str>| RequestSignal::ToolStarted {
            agent_id: agent.map(str::to_owned),
        };
        let mut session = asked_in_terminal();
        session.settle(&started(None));
        session.settle(&started(Some("a2")));
        session.settle(&RequestSignal::StoppedWaiting);
        session.settle(&RequestSignal::TurnEnded);
        assert_eq!(ids(session.requests()), ["r-1"], "others say nothing of it");

        assert_eq!(ids(&session.settle(&started(Some("a1")))), ["r-1"]);
        let ended = RequestSignal::SubagentStopped {
            agent_id: "a1".to_owned(),
        };
        assert_eq!(ids(&asked_in_terminal().settle(&ended)), ["r-1"]);
    }

    #[test]
    fn a_tool_starting_does_not_settle_a_request_whose_hook_waits() {
        let mut session = SessionRequests::new(session());
        session.receive(by("r-1", "ls", 1_000, "a1"));

        session.settle(&RequestSignal::ToolStarted {
            agent_id: Some("a1".to_owned()),
        });

        assert_eq!(ids(session.requests()), ["r-1"]);
    }

    #[test]
    fn forgetting_removes_everything() {
        let mut session = SessionRequests::new(session());
        session.receive(bash("r-1", "ls", 1_000));
        session.settle(&ran("pwd", 900));

        assert_eq!(ids(&session.forget_all()), ["r-1"]);
        assert!(session.is_empty());
    }
}
