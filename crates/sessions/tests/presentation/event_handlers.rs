use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};

use projects::{ProjectClosed, ProjectId};
use providers::{ProviderKind, ProviderKindView};
use serde_json::json;
use sessions::wiring::{SessionHandlers, SessionPorts};
use sessions::{
    ActivityFeedItem, ListOpenSessionsQuery, ListRestorableSessionsQuery, SessionActivity,
    SessionActivityFeed, SessionError, SessionEvent, SessionLaunch, SessionOutput,
    SessionTerminals, TerminalRef,
};
use shared::{BroadcastEventBus, EventBus, EventSubscription, Id};
use terminals::TerminalExited;
use test_support::{TIMEOUT, eventually, fixed_clock};

use crate::fakes::{
    FakeDiscovery, FakeProjectRoots, FakeProjectWorktrees, FakeTerminals, Fixture, ROOT,
    create_command, fixture, output, status_json, terminal,
};

struct Buses {
    exits: BroadcastEventBus<TerminalExited>,
    closed: BroadcastEventBus<ProjectClosed>,
}

fn reacting() -> (Fixture, Buses) {
    let fixture = fixture();
    let buses = Buses {
        exits: BroadcastEventBus::default(),
        closed: BroadcastEventBus::default(),
    };
    {
        // As the app does: its subscribers run on Tauri's runtime.
        let _runtime = tauri::async_runtime::handle().inner().enter();
        fixture
            .handlers
            .start_event_handlers(&buses.exits, &buses.closed)
            .expect("event handlers started");
    }
    (fixture, buses)
}

#[test]
fn a_terminal_exit_marks_its_session_exited() {
    let (fixture, buses) = reacting();
    let session = fixture.create(None);

    buses.exits.publish(TerminalExited {
        terminal_id: Id::parse(&terminal(1)).expect("uuid"),
        session_id: Id::parse(&session.id).expect("uuid"),
        exit_code: 5,
    });

    assert!(
        eventually(TIMEOUT, || {
            let listed = fixture
                .handlers
                .list_open_sessions
                .handle(ListOpenSessionsQuery {});
            status_json(&listed[0]) == json!({ "state": "exited", "code": 5 })
        }),
        "the session never exited"
    );
}

#[test]
fn closing_a_project_suspends_its_sessions_for_restore() {
    let (fixture, buses) = reacting();
    fixture.create(None);
    fixture.create(None);

    buses.closed.publish(ProjectClosed {
        project_id: fixture.project,
    });

    assert!(
        eventually(TIMEOUT, || fixture
            .handlers
            .list_restorable_sessions
            .handle(ListRestorableSessionsQuery {})
            .len()
            == 2),
        "sessions not offered for restore"
    );
    assert_eq!(fixture.terminals.stopped().len(), 2);
}

#[test]
fn another_projects_closing_leaves_the_sessions_open() {
    let (fixture, buses) = reacting();
    fixture.create(None);
    let other = fixture.projects.open("/work/other");
    let sentinel = fixture
        .handlers
        .create_session
        .handle(
            create_command(other, ProviderKindView::Claude, None),
            output(),
        )
        .expect("created");

    buses.closed.publish(ProjectClosed {
        project_id: ProjectId::new(),
    });
    // Handled after it (one subscriber, in order): once this one is done, so is the first.
    buses.closed.publish(ProjectClosed { project_id: other });

    let suspended = || -> Vec<String> {
        fixture
            .handlers
            .list_restorable_sessions
            .handle(ListRestorableSessionsQuery {})
            .into_iter()
            .map(|session| session.id)
            .collect()
    };
    assert!(
        eventually(TIMEOUT, || !suspended().is_empty()),
        "the other project's session was never suspended"
    );
    assert_eq!(suspended(), [sentinel.id]);
    assert_eq!(fixture.terminals.stopped().len(), 1);
}

#[test]
fn a_codex_session_that_starts_running_gets_its_cli_session_id_bound() {
    let (fixture, _buses) = reacting();
    fixture.discovery.will_find(&["rollout-id"]);

    fixture.create_of(ProviderKindView::Codex, None);

    assert!(
        eventually(TIMEOUT, || {
            let listed = fixture
                .handlers
                .list_open_sessions
                .handle(ListOpenSessionsQuery {});
            listed[0].provider_session_id.as_deref() == Some("rollout-id")
        }),
        "the id was never bound"
    );
    assert_eq!(fixture.discovery.waits().len(), 1, "looked for once");
}

#[test]
fn a_claude_session_that_starts_running_is_not_looked_for() {
    let (fixture, _buses) = reacting();
    fixture.discovery.will_find(&["rollout-id"]);

    fixture.create(None);
    // Its start is handled before this one's (one subscriber, in order).
    let codex = fixture.create_of(ProviderKindView::Codex, None);

    assert!(
        eventually(TIMEOUT, || fixture
            .view(&codex.id)
            .provider_session_id
            .as_deref()
            == Some("rollout-id")),
        "the Codex session's id was never bound"
    );
    let looked_for: Vec<_> = fixture
        .discovery
        .waits()
        .into_iter()
        .map(|(provider, ..)| provider)
        .collect();
    assert_eq!(looked_for, [ProviderKind::Codex]);
}

/// A feed the test writes to: what the Provider module would deliver, lost reports included.
struct TestFeed(BroadcastEventBus<ActivityFeedItem>);

impl SessionActivityFeed for TestFeed {
    fn subscribe(&self) -> EventSubscription<ActivityFeedItem> {
        self.0.subscribe()
    }
}

#[test]
fn lost_activity_resyncs_the_sessions_and_so_does_a_flood_that_outruns_the_handler() {
    let fixture = fixture();
    // Room for one item: a burst overruns the handler's subscription (a forced lag).
    let feed = TestFeed(BroadcastEventBus::new(1));
    {
        let _runtime = tauri::async_runtime::handle().inner().enter();
        fixture
            .handlers
            .start_activity_tracking_from(&feed)
            .expect("activity tracking started");
    }
    let session = fixture.create(None);
    let mut printed = 0;
    // Idle by its reports; it prints: only a resynced session turns working.
    let turns_working = |printed: &mut u64| {
        eventually(TIMEOUT, || {
            fixture.advance(30);
            *printed += 10;
            fixture.terminals.print(&terminal(1), *printed);
            fixture.track_output();
            status_json(&fixture.view(&session.id)) == json!({ "state": "working" })
        })
    };

    fixture.report(&session, SessionActivity::Idle);
    fixture.advance(30);
    fixture.terminals.print(&terminal(1), 5);
    fixture.track_output();
    assert_eq!(
        status_json(&fixture.view(&session.id)),
        json!({ "state": "idle" }),
        "its reports are trusted"
    );
    printed += 5;
    feed.0.publish(ActivityFeedItem::Lost { skipped: 7 });
    assert!(turns_working(&mut printed), "a lost report never resynced");

    fixture.report(&session, SessionActivity::Idle);
    // Reports of a session the app does not have: they only overrun the handler.
    let elsewhere = sessions::SessionId::new();
    for _ in 0..500 {
        feed.0
            .publish(ActivityFeedItem::Reported(idle_report(elsewhere, &fixture)));
    }
    assert!(
        turns_working(&mut printed),
        "the lagged handler never resynced"
    );
}

fn idle_report(session_id: sessions::SessionId, fixture: &Fixture) -> sessions::ReportedActivity {
    sessions::ReportedActivity {
        session_id,
        provider_session_id: None,
        cwd: None,
        at: shared::Clock::now(fixture.clock.as_ref()),
        fired: None,
        tool: None,
        activity: SessionActivity::Idle,
    }
}

/// `FakeTerminals` whose `stop` records the name of the thread it runs on, then waits while the
/// gate is closed: a slow handler, observable.
#[derive(Default)]
struct GatedTerminals {
    inner: FakeTerminals,
    closed: Mutex<bool>,
    opened: Condvar,
    stopped_on: Mutex<Vec<Option<String>>>,
}

impl GatedTerminals {
    fn close_gate(&self) {
        *self.closed.lock().expect("lock") = true;
    }

    fn open_gate(&self) {
        *self.closed.lock().expect("lock") = false;
        self.opened.notify_all();
    }

    fn stopped_on(&self) -> Vec<Option<String>> {
        self.stopped_on.lock().expect("lock").clone()
    }
}

impl SessionTerminals for GatedTerminals {
    fn start(
        &self,
        launch: &SessionLaunch,
        output: Arc<dyn SessionOutput>,
    ) -> Result<TerminalRef, SessionError> {
        self.inner.start(launch, output)
    }

    fn write(&self, terminal: &TerminalRef, data: &str) -> Result<(), SessionError> {
        self.inner.write(terminal, data)
    }

    fn stop(&self, terminal: &TerminalRef) -> Result<(), SessionError> {
        self.stopped_on
            .lock()
            .expect("lock")
            .push(std::thread::current().name().map(str::to_owned));
        let closed = self.closed.lock().expect("lock");
        let (_open, _timeout) = self
            .opened
            .wait_timeout_while(closed, TIMEOUT, |closed| *closed)
            .expect("lock");
        self.inner.stop(terminal)
    }

    fn output_bytes(&self, terminal: &TerminalRef) -> Option<u64> {
        self.inner.output_bytes(terminal)
    }

    fn current_directory(&self, terminal: &TerminalRef) -> Option<PathBuf> {
        self.inner.current_directory(terminal)
    }

    fn process_id(&self, terminal: &TerminalRef) -> Option<u32> {
        self.inner.process_id(terminal)
    }
}

/// Session handlers on `GatedTerminals`, with two open projects.
struct Gated {
    handlers: SessionHandlers,
    terminals: Arc<GatedTerminals>,
    buses: Buses,
    project: ProjectId,
    other_project: ProjectId,
}

fn gated() -> Gated {
    let projects = Arc::new(FakeProjectRoots::default());
    let project = projects.open(ROOT);
    let other_project = projects.open("/work/other");
    let terminals = Arc::new(GatedTerminals::default());
    let handlers = SessionHandlers::build(SessionPorts {
        worktrees: Arc::new(FakeProjectWorktrees::default()),
        ..SessionPorts::in_memory(
            projects,
            terminals.clone(),
            Arc::new(FakeDiscovery::default()),
            fixed_clock(1_000),
            Arc::new(BroadcastEventBus::<SessionEvent>::default()),
        )
    });
    Gated {
        handlers,
        terminals,
        buses: Buses {
            exits: BroadcastEventBus::default(),
            closed: BroadcastEventBus::default(),
        },
        project,
        other_project,
    }
}

impl Gated {
    fn create_in(&self, project: ProjectId) -> sessions::SessionView {
        self.handlers
            .create_session
            .handle(
                create_command(project, ProviderKindView::Claude, None),
                output(),
            )
            .expect("created")
    }
}

#[test]
fn event_handlers_run_on_the_blocking_pool_not_on_the_async_workers() {
    // One async worker, this thread (inside `block_on`); the blocking pool's threads are named.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .thread_name("sessions-blocking")
        .enable_time()
        .build()
        .expect("runtime");
    let gated = gated();
    {
        let _context = runtime.enter();
        gated
            .handlers
            .start_event_handlers(&gated.buses.exits, &gated.buses.closed)
            .expect("event handlers started");
    }
    gated.create_in(gated.project);

    gated.buses.closed.publish(ProjectClosed {
        project_id: gated.project,
    });
    // Waited for off the async worker (this thread, inside `block_on`), which runs the
    // subscriber meanwhile.
    let terminals = gated.terminals.clone();
    let stopped = runtime
        .block_on(async {
            tokio::task::spawn_blocking(move || {
                eventually(TIMEOUT, || !terminals.stopped_on().is_empty())
            })
            .await
        })
        .expect("waited");

    assert!(stopped, "the closed project's session was never stopped");
    assert_eq!(
        gated.terminals.stopped_on(),
        [Some("sessions-blocking".to_owned())]
    );
}

#[test]
fn a_slow_handler_does_not_delay_another_subscriber() {
    let gated = gated();
    {
        let _runtime = tauri::async_runtime::handle().inner().enter();
        gated
            .handlers
            .start_event_handlers(&gated.buses.exits, &gated.buses.closed)
            .expect("event handlers started");
    }
    gated.create_in(gated.project);
    let other = gated.create_in(gated.other_project);
    gated.terminals.close_gate();

    // Suspending the closed project's session blocks while it stops its terminal.
    gated.buses.closed.publish(ProjectClosed {
        project_id: gated.project,
    });
    assert!(
        eventually(TIMEOUT, || !gated.terminals.stopped_on().is_empty()),
        "the slow handler never started"
    );
    gated.buses.exits.publish(TerminalExited {
        terminal_id: Id::parse(&terminal(2)).expect("uuid"),
        session_id: Id::parse(&other.id).expect("uuid"),
        exit_code: 3,
    });
    let exited = eventually(TIMEOUT, || {
        gated
            .handlers
            .list_open_sessions
            .handle(ListOpenSessionsQuery {})
            .iter()
            .any(|session| {
                session.id == other.id
                    && status_json(session) == json!({ "state": "exited", "code": 3 })
            })
    });
    gated.terminals.open_gate();

    assert!(exited, "the exit waited for the slow handler");
}
