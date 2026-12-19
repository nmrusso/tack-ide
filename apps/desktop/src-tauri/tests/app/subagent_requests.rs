//! A background subagent's permission request through the real modules, wired as in `run()`: its
//! hooks reach the Agents and Inbox modules, the subagent waits for the user until the request is
//! answered, and the user hears about it once. A fake `claude` stands in for the real one.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::path::Path;
use std::sync::{Arc, Mutex};
use test_support::unix::symlink;

use agents::wiring::AgentHandlers;
use agents::{AgentStatusView, FindSessionAgentsQuery};
use inbox::wiring::InboxHandlers;
use inbox::{AnswerPendingRequestCommand, RequestAnswerView};
use projects::OpenProjectCommand;
use projects::wiring::ProjectHandlers;
use providers::wiring::{ProviderHandlers, activity_source};
use providers::{
    ActivityReported, ClaudeHook, ClaudeHookEvent, ClaudePermissionRequest, ClaudeSubagent,
    HookDecisionError, HookDecisions, HookRequestId, PermissionDecision, ProviderActivity,
    ProviderKindView,
};
use serde_json::json;
use sessions::wiring::SessionHandlers;
use sessions::{
    AttentionNotice, AttentionNotifier, CreateSessionCommand, SessionOutput, SessionView,
    SetNotificationTextsCommand,
};
use settings::wiring::SettingsHandlers;
use shared::{
    BroadcastEventBus, EventBus, FixedProcessEnvironment, SessionId, SystemClock, Timestamp,
};
use storage::Database;
use terminals::wiring::TerminalHandlers;
use test_support::{ScratchDir, TIMEOUT, eventually, open_migrated_database, scratch_dir};

const AGENT: &str = "a9f7d9df48e7b6959";

#[derive(Default)]
struct Shown(Mutex<Vec<AttentionNotice>>);

impl AttentionNotifier for Shown {
    fn notify(&self, notice: AttentionNotice) {
        self.0.lock().expect("lock").push(notice);
    }
}

/// Every waiting hook takes its answer.
struct Delivered;

impl HookDecisions for Delivered {
    fn send(
        &self,
        _request: &HookRequestId,
        _decision: Option<&PermissionDecision>,
    ) -> Result<(), HookDecisionError> {
        Ok(())
    }
}

/// Nobody reads the session's output.
struct Unread;

impl SessionOutput for Unread {
    fn send(&self, _chunk: Vec<u8>) {}
}

fn subagent() -> ClaudeSubagent {
    ClaudeSubagent {
        agent_id: AGENT.to_owned(),
        agent_type: Some("Explore".to_owned()),
    }
}

fn hook(session: SessionId, hook: ClaudeHook) -> ActivityReported {
    ActivityReported {
        session_id: session,
        at: Timestamp::from_millis(1_800_000_000_000),
        fired: None,
        activity: ProviderActivity::Claude(ClaudeHookEvent {
            claude_session_id: None,
            transcript_path: None,
            cwd: None,
            hook,
        }),
    }
}

/// The modules a subagent's request goes through, with its notifications shown in `shown`.
struct Modules {
    scratch: ScratchDir,
    _database: Database,
    projects: ProjectHandlers,
    terminals: TerminalHandlers,
    sessions: SessionHandlers,
    agents: AgentHandlers,
    inbox: InboxHandlers,
    activity: Arc<BroadcastEventBus<ActivityReported>>,
    shown: Arc<Shown>,
}

fn modules() -> Modules {
    let scratch = scratch_dir();
    let bin = scratch.folder("bin");
    symlink(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake_claude.sh"),
        bin.join("claude"),
    )
    .expect("fake claude");
    let database = open_migrated_database(scratch.path());
    let settings = SettingsHandlers::in_memory();
    let clock = Arc::new(SystemClock);
    let projects = ProjectHandlers::new(database.pool().clone(), clock.clone());
    let providers = ProviderHandlers::new(
        Arc::new(FixedProcessEnvironment::new(vec![(
            "PATH".to_owned(),
            bin.display().to_string(),
        )])),
        None,
        None,
    );
    let terminals = TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(std::env::vars().collect())),
        &settings,
    );
    let sessions = SessionHandlers::new(
        database.pool().clone(),
        &projects,
        &providers,
        &terminals,
        &settings,
        clock.clone(),
    );
    let agents = AgentHandlers::new(sessions.clone(), projects.clone(), &settings, clock.clone());
    let inbox = InboxHandlers::new(agents.clone(), sessions.clone(), Arc::new(Delivered), clock);
    let activity = Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let shown = Arc::new(Shown::default());
    {
        // As the app does: the subscribers run on Tauri's runtime.
        let _runtime = tauri::async_runtime::handle().inner().enter();
        let source = activity_source(activity.clone());
        agents
            .start_event_handlers(source.as_ref())
            .expect("agents subscribed");
        inbox
            .start_event_handlers(source.as_ref())
            .expect("inbox subscribed");
        inbox
            .notify_subagent_requests(sessions.clone(), shown.clone())
            .expect("notifications subscribed");
    }
    sessions
        .set_notification_texts
        .handle(SetNotificationTextsCommand {
            permission: "Needs your permission".to_owned(),
            question: String::new(),
            plan_approval: String::new(),
            waiting: String::new(),
            finished: String::new(),
        });
    Modules {
        scratch,
        _database: database,
        projects,
        terminals,
        sessions,
        agents,
        inbox,
        activity,
        shown,
    }
}

impl Modules {
    /// A running session named "Fix login".
    fn session(&self) -> SessionView {
        let project = self
            .projects
            .open_project
            .handle(OpenProjectCommand {
                path: self.scratch.folder("project").display().to_string(),
            })
            .expect("project opened");
        self.sessions
            .create_session
            .handle(
                CreateSessionCommand {
                    project_id: project.id,
                    provider: ProviderKindView::Claude,
                    name: Some("Fix login".to_owned()),
                    launch_options: None,
                    worktree: None,
                    cols: 80,
                    rows: 24,
                },
                Arc::new(Unread),
            )
            .expect("session created")
    }

    fn status(&self, session: SessionId) -> Option<AgentStatusView> {
        self.agents
            .find_session_agents
            .handle(FindSessionAgentsQuery {
                session_id: session,
            })
            .first()
            .map(|run| run.status.clone())
    }
}

#[test]
fn a_subagent_waits_until_its_request_is_answered_and_is_notified_once() {
    let app = modules();
    let session = app.session();
    let id = SessionId::parse(&session.id).expect("id");
    app.activity
        .publish(hook(id, ClaudeHook::SubagentStart(subagent())));
    app.activity.publish(hook(
        id,
        ClaudeHook::PermissionRequest(ClaudePermissionRequest {
            tool_name: "Bash".to_owned(),
            tool_input: json!({ "command": "pnpm test" }),
            suggestions: Vec::new(),
            permission_mode: None,
            subagent: Some(subagent()),
            awaiting: HookRequestId::parse("r-1"),
        }),
    ));

    assert!(
        eventually(TIMEOUT, || matches!(
            app.status(id),
            Some(AgentStatusView::Waiting { .. })
        )),
        "never waiting: {:?}",
        app.status(id)
    );
    assert!(
        eventually(TIMEOUT, || !app.shown.0.lock().expect("lock").is_empty()),
        "never notified"
    );

    app.inbox
        .answer_pending_request
        .handle(AnswerPendingRequestCommand {
            session_id: session.id.clone(),
            request_id: "r-1".to_owned(),
            answer: RequestAnswerView::Allow,
        })
        .expect("answered");

    assert_eq!(app.status(id), Some(AgentStatusView::Running));
    assert_eq!(
        *app.shown.0.lock().expect("lock"),
        [AttentionNotice {
            session_id: session.id,
            title: "Explore · Fix login".to_owned(),
            body: "Needs your permission".to_owned(),
        }]
    );
    app.sessions.shutdown();
    app.terminals.shutdown();
}
