//! Fakes of the Inbox module's ports, and the hooks it is fed with.

use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use inbox::wiring::{InboxHandlers, InboxPorts};
use inbox::{
    PendingRequestsChanged, SessionProviders, SubagentDirectory, SubagentWaits, WaitingSubagent,
};
use providers::{
    ActivityReported, ClaudeHook, ClaudeHookEvent, ClaudePermissionRequest, ClaudeSubagent,
    ClaudeToolUse, HookDecisionError, HookDecisions, HookRequestId, HookStamp, HookWaitEnd,
    PermissionDecision, ProviderActivity, ProviderKind,
};
use serde_json::{Value, json};
use shared::{BroadcastEventBus, EventBus, EventSubscription, FixedClock, SessionId, Timestamp};
use test_support::{drain, fixed_clock};

pub const SESSION: &str = "0190aaaa-0000-7000-8000-000000000001";
pub const OTHER_SESSION: &str = "0190aaaa-0000-7000-8000-000000000002";
pub const SUBAGENT: &str = "a9f7d9df48e7b6959";

pub fn session() -> SessionId {
    SessionId::parse(SESSION).expect("id")
}

pub fn other_session() -> SessionId {
    SessionId::parse(OTHER_SESSION).expect("id")
}

/// What the app sent to each waiting hook (`None`: released without a decision).
#[derive(Default)]
pub struct FakeHookDecisions {
    pub sent: Mutex<Vec<(String, Option<PermissionDecision>)>>,
    /// Hooks that went away: sending to them fails.
    pub gone: Mutex<Vec<String>>,
    /// Hooks still registered whose connection broke: writing the reply fails.
    pub broken: Mutex<Vec<String>>,
}

impl FakeHookDecisions {
    pub fn sent(&self) -> Vec<(String, Option<PermissionDecision>)> {
        self.sent.lock().expect("lock").clone()
    }

    pub fn go_away(&self, request: &str) {
        self.gone.lock().expect("lock").push(request.to_owned());
    }

    pub fn break_connection(&self, request: &str) {
        self.broken.lock().expect("lock").push(request.to_owned());
    }
}

impl HookDecisions for FakeHookDecisions {
    fn send(
        &self,
        request: &HookRequestId,
        decision: Option<&PermissionDecision>,
    ) -> Result<(), HookDecisionError> {
        let id = request.to_string();
        if self.gone.lock().expect("lock").contains(&id) {
            return Err(HookDecisionError::Gone(request.clone()));
        }
        if self.broken.lock().expect("lock").contains(&id) {
            return Err(HookDecisionError::Undelivered {
                request: request.clone(),
                cause: io::Error::new(io::ErrorKind::BrokenPipe, "fake broken connection"),
            });
        }
        self.sent
            .lock()
            .expect("lock")
            .push((request.to_string(), decision.cloned()));
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeSubagentDirectory {
    pub descriptions: HashMap<String, String>,
}

impl SubagentDirectory for FakeSubagentDirectory {
    fn description(&self, session_id: SessionId, agent_id: &str) -> Option<String> {
        (session_id == session())
            .then(|| self.descriptions.get(agent_id).cloned())
            .flatten()
    }
}

#[derive(Default)]
pub struct FakeSessionProviders {
    pub providers: HashMap<String, ProviderKind>,
}

impl SessionProviders for FakeSessionProviders {
    fn provider_of(&self, session_id: SessionId) -> Option<ProviderKind> {
        self.providers.get(&session_id.to_string()).copied()
    }
}

/// Which subagents were told to wait, change by change.
#[derive(Default)]
pub struct FakeSubagentWaits {
    pub told: Mutex<Vec<(SessionId, Vec<WaitingSubagent>)>>,
}

impl SubagentWaits for FakeSubagentWaits {
    fn set_waiting(&self, session_id: SessionId, waiting: Vec<WaitingSubagent>) {
        self.told.lock().expect("lock").push((session_id, waiting));
    }
}

pub struct Inbox {
    pub handlers: InboxHandlers,
    pub decisions: Arc<FakeHookDecisions>,
    pub waits: Arc<FakeSubagentWaits>,
    pub changes: EventSubscription<PendingRequestsChanged>,
    pub clock: Arc<FixedClock>,
}

pub fn inbox() -> Inbox {
    let decisions = Arc::new(FakeHookDecisions::default());
    let bus: Arc<dyn EventBus<PendingRequestsChanged>> =
        Arc::new(BroadcastEventBus::<PendingRequestsChanged>::default());
    let changes = bus.subscribe();
    let clock = fixed_clock(1_765_000_000_000);
    let mut descriptions = HashMap::new();
    descriptions.insert(SUBAGENT.to_owned(), "Run the one-liner".to_owned());
    let mut providers = HashMap::new();
    providers.insert(SESSION.to_owned(), ProviderKind::Claude);
    providers.insert(OTHER_SESSION.to_owned(), ProviderKind::Codex);
    let waits = Arc::new(FakeSubagentWaits::default());
    let handlers = InboxHandlers::build(InboxPorts {
        decisions: decisions.clone(),
        agents: Arc::new(FakeSubagentDirectory { descriptions }),
        waits: waits.clone(),
        sessions: Arc::new(FakeSessionProviders { providers }),
        clock: clock.clone(),
        changed: bus,
    });
    Inbox {
        handlers,
        decisions,
        waits,
        changes,
        clock,
    }
}

impl Inbox {
    pub fn record(&self, activity: ActivityReported) {
        self.handlers
            .record_request_activity
            .handle(inbox::RecordRequestActivityCommand { activity });
    }

    /// The subagents last told to wait, with since when (`None`: never told).
    pub fn waiting(&self) -> Option<Vec<(String, i64)>> {
        self.waits
            .told
            .lock()
            .expect("lock")
            .last()
            .map(|(_, waiting)| {
                waiting
                    .iter()
                    .map(|subagent| (subagent.agent_id.clone(), subagent.since.as_millis()))
                    .collect()
            })
    }

    /// Every change published so far.
    pub fn changes(&mut self) -> Vec<PendingRequestsChanged> {
        drain(&mut self.changes)
    }

    pub fn pending_ids(&self) -> Vec<String> {
        self.handlers
            .list_pending_requests
            .handle(inbox::ListPendingRequestsQuery {})
            .into_iter()
            .map(|request| request.id)
            .collect()
    }
}

pub fn stamp(millis: i64) -> HookStamp {
    HookStamp {
        fired_at: Timestamp::from_millis(millis),
        seq: 0,
    }
}

fn claude(session: SessionId, fired: i64, hook: ClaudeHook) -> ActivityReported {
    ActivityReported {
        session_id: session,
        at: Timestamp::from_millis(fired),
        fired: Some(stamp(fired)),
        activity: ProviderActivity::Claude(ClaudeHookEvent {
            claude_session_id: Some("4e8e3628-7412-4e9f-8dbb-1faea0b9a087".to_owned()),
            transcript_path: None,
            cwd: Some(PathBuf::from("/tmp/spike/repo")),
            hook,
        }),
    }
}

pub fn subagent() -> ClaudeSubagent {
    ClaudeSubagent {
        agent_id: SUBAGENT.to_owned(),
        agent_type: Some("general-purpose".to_owned()),
    }
}

pub fn bash_input() -> Value {
    json!({ "command": "python3 -c 'print(6*7)'", "description": "Run python3 print(6*7)" })
}

pub fn suggestion() -> Value {
    json!({
        "type": "addRules",
        "rules": [{ "toolName": "Bash", "ruleContent": "python3 -c 'print(6*7)'" }],
        "behavior": "allow",
        "destination": "localSettings"
    })
}

pub fn question_input() -> Value {
    json!({ "questions": [{
        "question": "¿Qué color prefieres?",
        "header": "Color",
        "options": [
            { "label": "Rojo", "description": "Elegir rojo" },
            { "label": "Azul", "description": "Elegir azul" }
        ],
        "multiSelect": false
    }] })
}

pub fn plan_input() -> Value {
    json!({ "plan": "# Plan\n\nCreate `hello.txt`.", "planFilePath": "/home/user/.claude/plans/p.md" })
}

/// A `PermissionRequest` whose hook waits (request id `request`).
pub fn asked(
    session: SessionId,
    request: &str,
    fired: i64,
    tool_name: &str,
    tool_input: Value,
    agent: Option<ClaudeSubagent>,
) -> ActivityReported {
    claude(
        session,
        fired,
        ClaudeHook::PermissionRequest(ClaudePermissionRequest {
            tool_name: tool_name.to_owned(),
            tool_input,
            suggestions: if tool_name == "Bash" {
                vec![suggestion()]
            } else {
                Vec::new()
            },
            permission_mode: Some("default".to_owned()),
            subagent: agent,
            awaiting: HookRequestId::parse(request),
        }),
    )
}

pub fn asked_bash(request: &str, fired: i64) -> ActivityReported {
    asked(session(), request, fired, "Bash", bash_input(), None)
}

fn tool(tool_name: &str, tool_input: Value, agent: Option<ClaudeSubagent>) -> ClaudeToolUse {
    ClaudeToolUse {
        tool_name: tool_name.to_owned(),
        tool_use_id: Some("toolu_014cC6Rev2xdguSpGbbf6cDj".to_owned()),
        tool_input,
        subagent: agent,
        paths: Vec::new(),
    }
}

/// `PostToolUse` of that call.
pub fn ran(
    fired: i64,
    tool_name: &str,
    tool_input: Value,
    agent: Option<ClaudeSubagent>,
) -> ActivityReported {
    claude(
        session(),
        fired,
        ClaudeHook::PostToolUse {
            tool: tool(tool_name, tool_input, agent),
            duration_ms: Some(58),
            agent: None,
        },
    )
}

/// `PostToolUseFailure` of that call.
pub fn failed(fired: i64, tool_name: &str, tool_input: Value) -> ActivityReported {
    claude(
        session(),
        fired,
        ClaudeHook::PostToolUseFailure {
            tool: tool(tool_name, tool_input, None),
            error: Some("denied".to_owned()),
            is_interrupt: false,
        },
    )
}

pub fn hook(fired: i64, hook: ClaudeHook) -> ActivityReported {
    claude(session(), fired, hook)
}

/// `PreToolUse` of a call of `tool_name`.
pub fn started(fired: i64, tool_name: &str, agent: Option<ClaudeSubagent>) -> ActivityReported {
    hook(
        fired,
        ClaudeHook::PreToolUse(tool(tool_name, json!({}), agent)),
    )
}

/// The hook of `request` was killed.
pub fn hook_closed(request: &str) -> ActivityReported {
    hook_ended(request, HookWaitEnd::Cut, 9_999)
}

pub fn hook_ended(request: &str, end: HookWaitEnd, at: i64) -> ActivityReported {
    ActivityReported {
        session_id: session(),
        at: Timestamp::from_millis(at),
        fired: None,
        activity: ProviderActivity::HookRequestClosed {
            request: HookRequestId::parse(request).expect("id"),
            end,
        },
    }
}
