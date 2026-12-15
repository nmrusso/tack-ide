use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::{self, ThreadId};
use std::time::Duration;

use inbox::wiring::{InboxHandlers, InboxPorts};
use inbox::{
    ListPendingRequestsQuery, PendingRequestKindView, PendingRequestsChanged,
    RecordRequestActivityCommand, RequestKind, SessionProviders, SubagentAttention,
};
use providers::wiring::activity_source;
use providers::{
    ActivityReported, ClaudeHook, ClaudeHookEvent, ClaudePermissionRequest, ClaudeSubagent,
    HookDecisionError, HookDecisions, HookRequestId, HookWaitEnd, PermissionDecision,
    ProviderActivity, ProviderKind,
};
use serde_json::json;
use sessions::{SessionClosed, SessionEvent, SessionStatus, SessionStatusChanged, WaitReason};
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

#[derive(Default)]
struct Released(Mutex<Vec<String>>);

impl HookDecisions for Released {
    fn send(
        &self,
        request: &HookRequestId,
        _decision: Option<&PermissionDecision>,
    ) -> Result<(), HookDecisionError> {
        self.0.lock().expect("lock").push(request.to_string());
        Ok(())
    }
}

struct EveryoneCodex;

impl SessionProviders for EveryoneCodex {
    fn provider_of(&self, _session_id: SessionId) -> Option<ProviderKind> {
        Some(ProviderKind::Codex)
    }
}

fn handlers(released: Arc<Released>) -> InboxHandlers {
    everyone_codex(released)
}

/// The test defaults around `decisions`, every session running Codex.
fn everyone_codex(decisions: Arc<dyn HookDecisions>) -> InboxHandlers {
    InboxHandlers::build(InboxPorts {
        sessions: Arc::new(EveryoneCodex),
        ..InboxPorts::with_defaults(
            decisions,
            Arc::new(SystemClock),
            Arc::new(BroadcastEventBus::<PendingRequestsChanged>::default()),
        )
    })
}

fn listed(handlers: &InboxHandlers) -> Vec<(String, PendingRequestKindView)> {
    handlers
        .list_pending_requests
        .handle(ListPendingRequestsQuery {})
        .into_iter()
        .map(|request| (request.id, request.kind))
        .collect()
}

fn asked(session: SessionId, request: &str) -> ActivityReported {
    asked_by(session, request, None)
}

fn asked_by(
    session: SessionId,
    request: &str,
    subagent: Option<ClaudeSubagent>,
) -> ActivityReported {
    ActivityReported {
        session_id: session,
        at: Timestamp::from_millis(1_800_000_000_000),
        fired: None,
        activity: ProviderActivity::Claude(ClaudeHookEvent {
            claude_session_id: None,
            transcript_path: None,
            cwd: Some(PathBuf::from("/tmp/spike/repo")),
            hook: ClaudeHook::PermissionRequest(ClaudePermissionRequest {
                tool_name: "Bash".to_owned(),
                tool_input: json!({ "command": "ls" }),
                suggestions: Vec::new(),
                permission_mode: None,
                subagent,
                awaiting: HookRequestId::parse(request),
            }),
        }),
    }
}

fn hook_closed(request: &str, end: HookWaitEnd) -> ProviderActivity {
    ProviderActivity::HookRequestClosed {
        request: HookRequestId::parse(request).expect("id"),
        end,
    }
}

#[test]
fn reported_activity_reaches_the_inbox() {
    let runtime = runtime();
    let _subscribers_run_on = runtime.enter();
    let activity = Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let handlers = handlers(Arc::default());
    handlers
        .start_event_handlers(activity_source(activity.clone()).as_ref())
        .expect("subscribed");
    let session = SessionId::new();

    activity.publish(asked(session, "r-1"));
    assert!(
        eventually(TIMEOUT, || listed(&handlers)
            == [("r-1".to_owned(), PendingRequestKindView::Permission)]),
        "never listed"
    );

    activity.publish(ActivityReported {
        session_id: session,
        at: Timestamp::from_millis(1_800_000_000_001),
        fired: None,
        activity: hook_closed("r-1", HookWaitEnd::Cut),
    });
    assert!(
        eventually(TIMEOUT, || listed(&handlers).is_empty()),
        "never settled"
    );
}

#[test]
fn a_waiting_codex_session_is_listed_until_it_works_again() {
    let runtime = runtime();
    let _subscribers_run_on = runtime.enter();
    let session_events = Arc::new(BroadcastEventBus::<SessionEvent>::default());
    let handlers = handlers(Arc::default());
    handlers
        .track_sessions(session_events.as_ref())
        .expect("subscribed");
    let session = SessionId::new();
    let changed = |status| {
        SessionEvent::StatusChanged(SessionStatusChanged {
            session_id: session,
            status,
            terminal: None,
        })
    };

    session_events.publish(changed(SessionStatus::Waiting {
        reason: WaitReason::Unknown,
    }));
    assert!(
        eventually(TIMEOUT, || listed(&handlers)
            == [(
                format!("open-session-{session}"),
                PendingRequestKindView::OpenSession
            )]),
        "never listed"
    );

    session_events.publish(changed(SessionStatus::Working));
    assert!(
        eventually(TIMEOUT, || listed(&handlers).is_empty()),
        "never removed"
    );
}

#[test]
fn a_closed_session_leaves_the_inbox_and_its_hooks_are_released() {
    let runtime = runtime();
    let _subscribers_run_on = runtime.enter();
    let activity = Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let session_events = Arc::new(BroadcastEventBus::<SessionEvent>::default());
    let released = Arc::new(Released::default());
    let handlers = handlers(released.clone());
    handlers
        .start_event_handlers(activity_source(activity.clone()).as_ref())
        .expect("subscribed");
    handlers
        .track_sessions(session_events.as_ref())
        .expect("subscribed");
    let session = SessionId::new();
    activity.publish(asked(session, "r-1"));
    assert!(
        eventually(TIMEOUT, || !listed(&handlers).is_empty()),
        "never listed"
    );

    session_events.publish(SessionEvent::Closed(SessionClosed {
        session_id: session,
        project_id: projects::ProjectId::new(),
    }));

    assert!(
        eventually(TIMEOUT, || listed(&handlers).is_empty()),
        "never forgotten"
    );
    assert_eq!(*released.0.lock().expect("lock"), ["r-1"]);
}

/// A crash or a kill sends no `SessionEnd`: what its CLI asked, in the terminal too, is over.
#[test]
fn what_a_session_asked_is_settled_when_its_cli_no_longer_runs() {
    let stopped = [
        SessionStatus::Exited { code: 1 },
        SessionStatus::Interrupted,
        SessionStatus::Starting,
    ];
    for status in stopped {
        let runtime = runtime();
        let _subscribers_run_on = runtime.enter();
        let session_events = Arc::new(BroadcastEventBus::<SessionEvent>::default());
        let released = Arc::new(Released::default());
        let handlers = handlers(released.clone());
        handlers
            .track_sessions(session_events.as_ref())
            .expect("subscribed");
        let (session, other) = (SessionId::new(), SessionId::new());
        let explorer = || {
            Some(ClaudeSubagent {
                agent_id: "a1".to_owned(),
                agent_type: None,
            })
        };
        let record = |activity| {
            handlers
                .record_request_activity
                .handle(RecordRequestActivityCommand { activity });
        };
        let changed = |status| {
            SessionEvent::StatusChanged(SessionStatusChanged {
                session_id: session,
                status,
                terminal: None,
            })
        };
        record(asked_by(session, "r-terminal", explorer()));
        record(ActivityReported {
            session_id: session,
            at: Timestamp::from_millis(1_800_000_000_001),
            fired: None,
            activity: hook_closed("r-terminal", HookWaitEnd::RanOut),
        });
        record(asked_by(session, "r-waiting", explorer()));
        record(asked(session, "r-main"));
        record(asked(other, "r-other"));

        session_events.publish(changed(SessionStatus::Working));
        session_events.publish(changed(status.clone()));

        assert!(
            eventually(TIMEOUT, || listed(&handlers)
                == [("r-other".to_owned(), PendingRequestKindView::Permission)]),
            "{status:?}: {:?}",
            listed(&handlers)
        );
        assert!(
            eventually(TIMEOUT, || *released.0.lock().expect("lock")
                == ["r-waiting", "r-main"]),
            "a hook that outlived its CLI is let go"
        );
    }
}

/// Hook decisions that report the thread they are sent from, then block until the test
/// releases them (or drops the release).
struct SlowDecisions {
    entered: UnboundedSender<ThreadId>,
    release: Mutex<Receiver<()>>,
}

impl HookDecisions for SlowDecisions {
    fn send(
        &self,
        _request: &HookRequestId,
        _decision: Option<&PermissionDecision>,
    ) -> Result<(), HookDecisionError> {
        self.entered.send(thread::current().id()).ok();
        self.release
            .lock()
            .expect("lock")
            .recv_timeout(TIMEOUT * 3)
            .ok();
        Ok(())
    }
}

// One async worker (the test's thread): a handler run on it would stall every subscriber.
#[tokio::test]
async fn a_slow_handler_runs_off_the_async_workers_and_does_not_delay_another_subscriber() {
    let (entered, mut handler_threads) = unbounded_channel();
    let (release, released) = mpsc::channel();
    let activity = Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let session_events = Arc::new(BroadcastEventBus::<SessionEvent>::default());
    let handlers = everyone_codex(Arc::new(SlowDecisions {
        entered,
        release: Mutex::new(released),
    }));
    handlers
        .start_event_handlers(activity_source(activity.clone()).as_ref())
        .expect("subscribed");
    handlers
        .track_sessions(session_events.as_ref())
        .expect("subscribed");
    let closing = SessionId::new();
    handlers
        .record_request_activity
        .handle(RecordRequestActivityCommand {
            activity: asked(closing, "r-1"),
        });
    assert_eq!(listed(&handlers).len(), 1);

    // Closing the session releases its hook: the slow decision blocks that subscriber.
    session_events.publish(SessionEvent::Closed(SessionClosed {
        session_id: closing,
        project_id: projects::ProjectId::new(),
    }));
    let handler_thread = tokio::time::timeout(TIMEOUT, handler_threads.recv())
        .await
        .expect("the slow handler started")
        .expect("a thread");
    activity.publish(asked(SessionId::new(), "r-2"));
    let recorded = tokio::time::timeout(TIMEOUT, async {
        while listed(&handlers).iter().all(|(id, _)| id != "r-2") {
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
        recorded.is_ok(),
        "the other subscriber waited for the slow one"
    );
}

#[derive(Default)]
struct Asked(Mutex<Vec<(SessionId, Option<String>, RequestKind)>>);

impl SubagentAttention for Asked {
    fn ask(&self, session_id: SessionId, label: Option<&str>, kind: RequestKind) {
        self.0
            .lock()
            .expect("lock")
            .push((session_id, label.map(str::to_owned), kind));
    }
}

#[test]
fn each_request_of_a_subagent_is_notified_once_and_the_main_agents_never() {
    let runtime = runtime();
    let _subscribers_run_on = runtime.enter();
    let handlers = handlers(Arc::default());
    let notified = Arc::new(Asked::default());
    handlers
        .notify_subagent_requests_with(notified.clone())
        .expect("subscribed");
    let session = SessionId::new();
    let explorer = || {
        Some(ClaudeSubagent {
            agent_id: "a1".to_owned(),
            agent_type: Some("Explore".to_owned()),
        })
    };
    let record = |activity: ActivityReported| {
        handlers
            .record_request_activity
            .handle(RecordRequestActivityCommand { activity });
    };
    let count = || notified.0.lock().expect("lock").len();

    record(asked(session, "r-main"));
    record(asked_by(session, "r-1", explorer()));
    assert!(eventually(TIMEOUT, || count() == 1), "never notified");
    // The same request again and another one settled are no news.
    record(asked_by(session, "r-1", explorer()));
    record(ActivityReported {
        session_id: session,
        at: Timestamp::from_millis(1_800_000_000_001),
        fired: None,
        activity: hook_closed("r-main", HookWaitEnd::Cut),
    });
    record(asked_by(session, "r-2", explorer()));
    assert!(eventually(TIMEOUT, || count() == 2), "never notified");

    let asked = (session, Some("Explore".to_owned()), RequestKind::Permission);
    assert_eq!(
        *notified.0.lock().expect("lock"),
        [asked.clone(), asked],
        "once each"
    );
}
