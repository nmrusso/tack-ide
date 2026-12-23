use std::sync::Arc;

use files::{FileRoot, FilesChanged};
use providers::{ActivityReported, ActivitySource, ClaudeHook, ClaudeHookEvent, ProviderActivity};
use sessions::{SessionClosed, SessionEvent, SessionStatus, SessionStatusChanged};
use shared::{BroadcastEventBus, Clock, EventBus, EventSubscription};
use test_support::{TIMEOUT, abs_path, eventually};

use crate::fakes::{CWD, Fixture, fixture, spelled};

#[derive(Default)]
struct Hooks(BroadcastEventBus<ActivityReported>);

impl ActivitySource for Hooks {
    fn subscribe(&self) -> EventSubscription<ActivityReported> {
        self.0.subscribe()
    }
}

/// The module following the buses of the others.
struct App {
    fixture: Fixture,
    hooks: Hooks,
    sessions: Arc<BroadcastEventBus<SessionEvent>>,
    files: Arc<BroadcastEventBus<FilesChanged>>,
    _runtime: tokio::runtime::Runtime,
}

fn start(fixture: Fixture) -> App {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let app = App {
        fixture,
        hooks: Hooks::default(),
        sessions: Arc::default(),
        files: Arc::default(),
        _runtime: runtime,
    };
    let _subscribers_run_on = app._runtime.enter();
    app.fixture
        .handlers
        .start_event_handlers(&app.hooks, app.sessions.as_ref(), app.files.as_ref())
        .expect("started");
    drop(_subscribers_run_on);
    app
}

#[test]
fn an_answer_a_cli_reports_lists_its_documents() {
    let app = start(fixture());
    app.fixture.files.file("/work/app/plan.md");

    app.hooks.0.publish(ActivityReported {
        session_id: app.fixture.session,
        at: app.fixture.clock.now(),
        fired: None,
        activity: ProviderActivity::Claude(ClaudeHookEvent {
            claude_session_id: None,
            transcript_path: None,
            cwd: Some(abs_path(CWD)),
            hook: ClaudeHook::Stop {
                last_assistant_message: Some("Wrote plan.md".to_owned()),
            },
        }),
    });

    assert!(eventually(TIMEOUT, || {
        app.fixture.paths() == spelled(&["/work/app/plan.md"])
    }));
}

#[test]
fn a_working_codex_sessions_changes_are_followed_until_it_closes() {
    let app = start(fixture());
    let path = abs_path("/work/app/shot.png");
    app.fixture.files.file("/work/app/shot.png");
    app.fixture
        .watch
        .listed
        .lock()
        .expect("lock")
        .insert(abs_path(CWD), vec![path.clone()]);
    app.fixture.sessions.change(app.fixture.session, |session| {
        session.followed_folder = Some(abs_path(CWD));
        session.working = true;
    });
    let held = || app.fixture.watch.held.lock().expect("lock").len();

    app.sessions
        .publish(SessionEvent::StatusChanged(SessionStatusChanged {
            session_id: app.fixture.session,
            status: SessionStatus::Working,
            terminal: None,
        }));
    assert!(eventually(TIMEOUT, || held() == 1));
    app.files.publish(FilesChanged {
        root: FileRoot::new(abs_path(CWD)).expect("root"),
        paths: vec![path],
    });
    assert!(eventually(TIMEOUT, || app.fixture.paths().len() == 1));

    let project_id =
        app.fixture.sessions.open.lock().expect("lock")[&app.fixture.session].project_id;
    app.fixture.sessions.close(app.fixture.session);
    app.sessions.publish(SessionEvent::Closed(SessionClosed {
        session_id: app.fixture.session,
        project_id,
    }));
    assert!(eventually(TIMEOUT, || {
        held() == 0 && app.fixture.paths().is_empty()
    }));
}

#[test]
fn the_start_drops_the_documents_of_sessions_that_went_meanwhile() {
    let fixture = fixture();
    fixture.files.file("/tmp/a.md");
    fixture.tool("Write", "/tmp/a.md", None);
    fixture.sessions.close(fixture.session);

    let app = start(fixture);

    assert!(app.fixture.paths().is_empty());
}
