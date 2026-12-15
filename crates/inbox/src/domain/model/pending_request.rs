use std::path::PathBuf;

use providers::{ClaudeTool, HookRequestId, HookStamp, PermissionDecision};
use serde_json::{Map, Value};
use shared::{SessionId, Timestamp};

use crate::domain::model::pending_request_id::PendingRequestId;
use crate::domain::types::finished_tool_call::FinishedToolCall;
use crate::domain::types::inbox_error::InboxError;
use crate::domain::types::request_answer::RequestAnswer;
use crate::domain::types::request_kind::RequestKind;
use crate::domain::types::request_signal::RequestSignal;
use crate::domain::types::requesting_agent::RequestingAgent;

/// Something a session (or one of its subagents) waits for the user to answer.
///
/// Hook requests (Claude `PermissionRequest`, kind by tool) are answerable from the app through
/// their waiting hook (`hook`); an `OpenSession` request (a Codex session waiting in its
/// terminal) only says where to go. A subagent's request whose hook waited all it can and ended
/// becomes one of those too (`ask_in_terminal`): its prompt is in the terminal from then on.
///
/// Rules:
/// - `decide`: which answers each kind takes and the decision sent to Claude.
/// - `is_settled_by`: when something that happened in the session means it is no longer asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRequest {
    id: PendingRequestId,
    session_id: SessionId,
    kind: RequestKind,
    hook: Option<HookRequestId>,
    agent: Option<RequestingAgent>,
    tool_name: Option<String>,
    tool_input: Value,
    suggestions: Vec<Value>,
    cwd: Option<PathBuf>,
    received_at: Timestamp,
    fired: Option<HookStamp>,
}

/// What a waiting hook reported, to make a request of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookRequest {
    pub session_id: SessionId,
    pub hook: HookRequestId,
    pub agent: Option<RequestingAgent>,
    pub tool_name: String,
    pub tool_input: Value,
    pub suggestions: Vec<Value>,
    pub cwd: Option<PathBuf>,
    pub received_at: Timestamp,
    pub fired: Option<HookStamp>,
}

impl PendingRequest {
    /// What the agent is told when the user denies without saying why.
    pub const DENIED: &'static str = "The user denied this request.";
    /// What the agent is told when the user sends a plan back without feedback.
    pub const KEEP_PLANNING: &'static str = "The user did not approve the plan yet: keep planning.";

    pub fn from_hook(request: HookRequest) -> Self {
        Self {
            id: PendingRequestId::of_hook(&request.hook),
            session_id: request.session_id,
            kind: RequestKind::of_tool(&request.tool_name),
            hook: Some(request.hook),
            agent: request.agent,
            tool_name: Some(request.tool_name),
            tool_input: request.tool_input,
            suggestions: request.suggestions,
            cwd: request.cwd,
            received_at: request.received_at,
            fired: request.fired,
        }
    }

    /// The session waits in its terminal for something the app cannot answer.
    pub fn open_session(session_id: SessionId, at: Timestamp) -> Self {
        Self {
            id: PendingRequestId::of_waiting_session(session_id),
            session_id,
            kind: RequestKind::OpenSession,
            hook: None,
            agent: None,
            tool_name: None,
            tool_input: Value::Null,
            suggestions: Vec::new(),
            cwd: None,
            received_at: at,
            fired: None,
        }
    }

    pub fn id(&self) -> &PendingRequestId {
        &self.id
    }

    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    pub fn kind(&self) -> RequestKind {
        self.kind
    }

    /// The hook waiting for the app's answer; `None` when only the terminal takes the answer.
    pub fn hook(&self) -> Option<&HookRequestId> {
        self.hook.as_ref()
    }

    /// The subagent asking; `None`: the session's main agent.
    pub fn agent(&self) -> Option<&RequestingAgent> {
        self.agent.as_ref()
    }

    pub fn tool_name(&self) -> Option<&str> {
        self.tool_name.as_deref()
    }

    /// The tool asked for, when the app tells it apart (`None` for an `OpenSession` request).
    pub fn tool(&self) -> Option<ClaudeTool> {
        self.tool_name.as_deref().and_then(ClaudeTool::from_name)
    }

    /// The tool call's input as Claude sent it (`Null` for an `OpenSession` request).
    pub fn tool_input(&self) -> &Value {
        &self.tool_input
    }

    /// Claude's "always allow …" suggestions, raw.
    pub fn suggestions(&self) -> &[Value] {
        &self.suggestions
    }

    pub fn cwd(&self) -> Option<&PathBuf> {
        self.cwd.as_ref()
    }

    pub fn received_at(&self) -> Timestamp {
        self.received_at
    }

    pub fn fired(&self) -> Option<HookStamp> {
        self.fired
    }

    pub fn is_from_main_agent(&self) -> bool {
        self.agent.is_none()
    }

    fn is_from_agent(&self, agent_id: Option<&str>) -> bool {
        self.agent.as_ref().map(|agent| agent.agent_id.as_str()) == agent_id
    }

    /// Its hook no longer waits: from now on only the terminal takes its answer.
    pub fn ask_in_terminal(&mut self) {
        self.hook = None;
        self.kind = RequestKind::OpenSession;
    }

    /// An agent's tool call asked about in the terminal only.
    pub fn is_asked_in_terminal(&self) -> bool {
        self.kind == RequestKind::OpenSession && self.tool_name.is_some()
    }

    /// Whether `call` is the call this request asked about: same agent, same tool, and its input
    /// holds every field of the request's (Claude adds `answers` to a question's input).
    pub fn asked_for(&self, call: &FinishedToolCall) -> bool {
        self.tool_name.as_deref() == Some(call.tool_name.as_str())
            && self.is_from_agent(call.agent_id.as_deref())
            && contains(&call.tool_input, &self.tool_input)
    }

    /// Whether `signal` means this request is no longer asked.
    pub fn is_settled_by(&self, signal: &RequestSignal) -> bool {
        match signal {
            RequestSignal::ToolFinished(call) => self.asked_for(call),
            RequestSignal::ToolStarted { agent_id } => {
                self.is_asked_in_terminal() && self.is_from_agent(agent_id.as_deref())
            }
            RequestSignal::TurnEnded => self.hook.is_some() && self.is_from_main_agent(),
            RequestSignal::SubagentStopped { agent_id } => self.is_from_agent(Some(agent_id)),
            RequestSignal::SessionEnded => true,
            RequestSignal::StoppedWaiting => {
                self.kind == RequestKind::OpenSession && self.is_from_main_agent()
            }
        }
    }

    /// The decision `answer` sends to Claude, if this kind of request takes it:
    ///
    /// | Kind | Allow | AllowAlways(n) | Deny(message) | Answers |
    /// | ---- | ----- | -------------- | ------------- | ------- |
    /// | Permission | allow | allow + suggestion n | deny | — |
    /// | Question | — | — | deny | allow with the input + `answers` |
    /// | Plan | — (only the terminal approves a plan) | — | deny: keep planning | — |
    /// | OpenSession | — | — | — | — |
    pub fn decide(&self, answer: &RequestAnswer) -> Result<PermissionDecision, InboxError> {
        match (self.kind, answer) {
            (RequestKind::OpenSession, _) => Err(InboxError::AnswerNotSupported(
                "this session waits in its terminal: answer it there".to_owned(),
            )),
            (RequestKind::Permission, RequestAnswer::Allow) => Ok(allow(None, Vec::new())),
            (RequestKind::Permission, RequestAnswer::AllowAlways { suggestion }) => {
                let rule = self.suggestions.get(*suggestion).ok_or_else(|| {
                    InboxError::InvalidAnswer(format!("no suggestion {suggestion}"))
                })?;
                Ok(allow(None, vec![rule.clone()]))
            }
            (RequestKind::Question, RequestAnswer::Answers(answers)) => {
                Ok(allow(Some(self.answered_input(answers)?), Vec::new()))
            }
            (RequestKind::Plan, RequestAnswer::Deny { message }) => {
                Ok(deny(message, Self::KEEP_PLANNING))
            }
            (_, RequestAnswer::Deny { message }) => Ok(deny(message, Self::DENIED)),
            (RequestKind::Plan, _) => Err(InboxError::AnswerNotSupported(
                "a plan is approved in its terminal; from here it can only be sent back".to_owned(),
            )),
            (RequestKind::Question, _) => Err(InboxError::AnswerNotSupported(
                "a question is answered with its answers".to_owned(),
            )),
            (RequestKind::Permission, RequestAnswer::Answers(_)) => Err(
                InboxError::AnswerNotSupported("a permission request takes no answers".to_owned()),
            ),
        }
    }

    /// The question's input with `answers` (by question text) added, as Claude takes it.
    fn answered_input(
        &self,
        answers: &std::collections::BTreeMap<String, String>,
    ) -> Result<Value, InboxError> {
        let asked: Vec<&str> = self
            .tool_input
            .get("questions")
            .and_then(Value::as_array)
            .map(|questions| {
                questions
                    .iter()
                    .filter_map(|question| question.get("question").and_then(Value::as_str))
                    .collect()
            })
            .unwrap_or_default();
        if answers.is_empty() {
            return Err(InboxError::InvalidAnswer("no answers".to_owned()));
        }
        let mut answered = Map::new();
        for (question, answer) in answers {
            if !asked.contains(&question.as_str()) {
                return Err(InboxError::InvalidAnswer(format!(
                    "`{question}` was not asked"
                )));
            }
            if answer.trim().is_empty() {
                return Err(InboxError::InvalidAnswer(format!(
                    "`{question}` has an empty answer"
                )));
            }
            answered.insert(question.clone(), Value::String(answer.clone()));
        }
        let mut input = match &self.tool_input {
            Value::Object(fields) => fields.clone(),
            _ => Map::new(),
        };
        input.insert("answers".to_owned(), Value::Object(answered));
        Ok(Value::Object(input))
    }
}

fn allow(updated_input: Option<Value>, updated_permissions: Vec<Value>) -> PermissionDecision {
    PermissionDecision::Allow {
        updated_input,
        updated_permissions,
    }
}

fn deny(message: &str, otherwise: &str) -> PermissionDecision {
    let message = message.trim();
    PermissionDecision::Deny {
        message: if message.is_empty() {
            otherwise.to_owned()
        } else {
            message.to_owned()
        },
        interrupt: false,
    }
}

/// Whether `whole` holds `part`: every field of an object `part` equal in `whole`; any other
/// `part` equal to `whole`.
fn contains(whole: &Value, part: &Value) -> bool {
    match (whole, part) {
        (Value::Object(whole), Value::Object(part)) => part
            .iter()
            .all(|(key, value)| whole.get(key) == Some(value)),
        _ => whole == part,
    }
}

#[cfg(test)]
mod tests;
