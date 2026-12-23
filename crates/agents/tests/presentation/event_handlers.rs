use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::{self, ThreadId};
use std::time::Duration;

use agents::wiring::{AgentHandlers, AgentPorts, transcript_reader, transcript_watcher};
use agents::{
    AgentError, AgentEvent, AgentLaunch, AgentTranscriptReader, FindSessionAgentsQuery,
    TranscriptPage, TranscriptStart,
};
use providers::wiring::activity_source;
use providers::{
    ActivityReported, ClaudeHook, ClaudeHookEvent, ClaudeSubagent, ClaudeToolUse, ProviderActivity,
};
use serde_json::json;
use sessions::{SessionClosed, SessionEvent, SessionStatus, SessionStatusChanged};
use shared::{BroadcastEventBus, EventBus, SessionId, SystemClock, Timestamp};
use test_support::{TIMEOUT, eventually};
use tokio::runtime::Runtime;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

/// The runtime the subscribers run on (the app runs them on Tauri's).
fn runtime() -> Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime")
}

fn reported(session: SessionId, hook: ClaudeHook) -> ActivityReported {
    ActivityReported {
        session_id: session,
        at: Timestamp::from_millis(1_800_000_000_000),
        fired: None,
        activity: ProviderActivity::Claude(ClaudeHookEvent {
            claude_session_id: Some("3f1c2a4e".to_owned()),
            transcript_path: Some(PathBuf::from(
                "/home/user/.claude/projects/p/3f1c2a4e.jsonl",
            )),
            cwd: None,
            hook,
        }),
    }
}

#[test]
fn reported_activity_reaches_the_session_subagents() {
    let runtime = runtime();
    let _subscribers_run_on = runtime.enter();
    let activity = Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let handlers = AgentHandlers::build(AgentPorts::with_defaults(
        transcript_reader(),
        transcript_watcher(Duration::from_secs(1)),
        Arc::new(SystemClock),
        Arc::new(BroadcastEventBus::<AgentEvent>::default()),
    ));
    handlers
        .start_event_handlers(activity_source(activity.clone()).as_ref())
        .expect("subscribed");
    let session = SessionId::new();

    activity.publish(reported(
        session,
        ClaudeHook::PreToolUse(ClaudeToolUse {
            tool_name: "Agent".to_owned(),
            tool_use_id: Some("toolu_1".to_owned()),
            tool_input: json!({ "description": "Count files", "subagent_type": "Explore" }),
            subagent: None,
            paths: Vec::new(),
        }),
    ));
    activity.publish(reported(
        session,
        ClaudeHook::SubagentStart(ClaudeSubagent {
            agent_id: "a1".to_owned(),
            agent_type: Some("Explore".to_owned()),
        }),
    ));

    let listed = || {
        handlers.find_session_agents.handle(FindSessionAgentsQuery {
            session_id: session,
        })
    };
    assert!(
        eventually(TIMEOUT, || listed().len() == 1),
        "never recorded"
    );
    assert_eq!(listed()[0].description.as_deref(), Some("Count files"));
}

#[test]
fn a_closed_session_forgets_its_subagents() {
    let runtime = runtime();
    let _subscribers_run_on = runtime.enter();
    let activity = Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let session_events = BroadcastEventBus::<SessionEvent>::default();
    let handlers = AgentHandlers::build(AgentPorts::with_defaults(
        transcript_reader(),
        transcript_watcher(Duration::from_secs(1)),
        Arc::new(SystemClock),
        Arc::new(BroadcastEventBus::<AgentEvent>::default()),
    ));
    handlers
        .start_event_handlers(activity_source(activity.clone()).as_ref())
        .expect("subscribed");
    handlers
        .forget_closed_sessions(&session_events)
        .expect("subscribed");
    let session = SessionId::new();
    activity.publish(reported(
        session,
        ClaudeHook::SubagentStart(ClaudeSubagent {
            agent_id: "a1".to_owned(),
            agent_type: Some("Explore".to_owned()),
        }),
    ));
    let listed = || {
        handlers.find_session_agents.handle(FindSessionAgentsQuery {
            session_id: session,
        })
    };
    assert!(
        eventually(TIMEOUT, || listed().len() == 1),
        "never recorded"
    );

    session_events.publish(SessionEvent::Closed(SessionClosed {
        session_id: session,
        project_id: projects::ProjectId::new(),
    }));

    assert!(
        eventually(TIMEOUT, || listed().is_empty()),
        "never forgotten"
    );
}

#[test]
fn a_session_whose_cli_exits_ends_its_running_subagents() {
    let runtime = runtime();
    let _subscribers_run_on = runtime.enter();
    let activity = Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let session_events = BroadcastEventBus::<SessionEvent>::default();
    let handlers = AgentHandlers::build(AgentPorts::with_defaults(
        transcript_reader(),
        transcript_watcher(Duration::from_secs(1)),
        Arc::new(SystemClock),
        Arc::new(BroadcastEventBus::<AgentEvent>::default()),
    ));
    handlers
        .start_event_handlers(activity_source(activity.clone()).as_ref())
        .expect("subscribed");
    handlers
        .end_stopped_sessions(&session_events)
        .expect("subscribed");
    let session = SessionId::new();
    activity.publish(reported(
        session,
        ClaudeHook::SubagentStart(ClaudeSubagent {
            agent_id: "a1".to_owned(),
            agent_type: Some("Explore".to_owned()),
        }),
    ));
    let state = || {
        handlers
            .find_session_agents
            .handle(FindSessionAgentsQuery {
                session_id: session,
            })
            .first()
            .map(|agent| serde_json::to_value(&agent.status).expect("json")["state"].clone())
    };
    assert!(
        eventually(TIMEOUT, || state() == Some(json!("running"))),
        "never recorded"
    );

    session_events.publish(SessionEvent::StatusChanged(SessionStatusChanged {
        session_id: session,
        status: SessionStatus::Exited { code: 0 },
        terminal: None,
    }));

    assert!(
        eventually(TIMEOUT, || state() == Some(json!("failed"))),
        "never ended"
    );
}

/// A transcript reader whose launch read of `agent-aslow` reports the thread it runs on, then
/// blocks until the test releases it (or drops the release).
struct SlowLaunches {
    entered: UnboundedSender<ThreadId>,
    release: Mutex<Receiver<()>>,
}

impl AgentTranscriptReader for SlowLaunches {
    fn read(
        &self,
        _path: &Path,
        _start: TranscriptStart,
        _max_lines: u32,
    ) -> Result<TranscriptPage, AgentError> {
        Ok(TranscriptPage::default())
    }

    fn last_write(&self, _path: &Path) -> Option<Timestamp> {
        None
    }

    fn launch_of(&self, transcript: &Path) -> Option<AgentLaunch> {
        if transcript.to_string_lossy().contains("agent-aslow") {
            self.entered.send(thread::current().id()).ok();
            self.release
                .lock()
                .expect("lock")
                .recv_timeout(TIMEOUT * 3)
                .ok();
        }
        None
    }

    fn finished_at(&self, _transcript: &Path) -> Option<Timestamp> {
        None
    }
}

fn subagent_started(session: SessionId, agent: &str) -> ActivityReported {
    reported(
        session,
        ClaudeHook::SubagentStart(ClaudeSubagent {
            agent_id: agent.to_owned(),
            agent_type: Some("Explore".to_owned()),
        }),
    )
}

// One async worker (the test's thread): a handler run on it would stall every subscriber.
#[tokio::test]
async fn a_slow_handler_runs_off_the_async_workers_and_does_not_delay_another_subscriber() {
    let (entered, mut handler_threads) = unbounded_channel();
    let (release, released) = mpsc::channel();
    let activity = Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let session_events = BroadcastEventBus::<SessionEvent>::default();
    let handlers = AgentHandlers::build(AgentPorts::with_defaults(
        Arc::new(SlowLaunches {
            entered,
            release: Mutex::new(released),
        }),
        transcript_watcher(Duration::from_secs(1)),
        Arc::new(SystemClock),
        Arc::new(BroadcastEventBus::<AgentEvent>::default()),
    ));
    handlers
        .start_event_handlers(activity_source(activity.clone()).as_ref())
        .expect("subscribed");
    handlers
        .forget_closed_sessions(&session_events)
        .expect("subscribed");
    let quick = SessionId::new();
    handlers
        .record_agent_activity
        .handle(agents::RecordAgentActivityCommand {
            activity: subagent_started(quick, "bquick"),
        });
    let listed = |session: SessionId| {
        handlers
            .find_session_agents
            .handle(FindSessionAgentsQuery {
                session_id: session,
            })
            .len()
    };
    assert_eq!(listed(quick), 1);

    activity.publish(subagent_started(SessionId::new(), "aslow"));
    let handler_thread = tokio::time::timeout(TIMEOUT, handler_threads.recv())
        .await
        .expect("the slow handler started")
        .expect("a thread");
    session_events.publish(SessionEvent::Closed(SessionClosed {
        session_id: quick,
        project_id: projects::ProjectId::new(),
    }));
    let forgotten = tokio::time::timeout(TIMEOUT, async {
        while listed(quick) != 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await;
    release.send(()).ok();

    assert_ne!(
        handler_thread,
        thread::current().id(),
        "on the async worker"
    );
    assert!(
        forgotten.is_ok(),
        "the other subscriber waited for the slow one"
    );
}
