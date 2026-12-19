//! `on_terminal_exited` runs its handler on the blocking pool: a slow one neither holds the
//! async worker nor delays another subscriber of the same bus.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use runs::wiring::{RunEvents, RunHandlers, RunPorts, in_memory_run_configurations};
use runs::{
    ListRunsQuery, PreviewEvent, RunStatusView, RunsChanged, SaveRunConfigurationCommand,
    StartRunCommand,
};
use shared::{BroadcastEventBus, Clock, EventBus, MutexExt, SessionId, Timestamp};
use terminals::{TerminalExited, TerminalId};

use crate::fakes::{
    APP_PORT, FakeHost, FakePreviewFiles, FakeProbe, FakePrompt, FakeSources, FakeSubagents,
    FakeTerminals, WORKTREE,
};
use test_support::{TIMEOUT, eventually};

const PATIENCE: Duration = Duration::from_secs(5);

/// A clock that, once held, makes the next reading wait until released (at most `PATIENCE`)
/// and records the thread it was read on: the exit handler reads it when a run ends.
struct HeldClock {
    held: Mutex<Option<Receiver<()>>>,
    read_on: Mutex<Option<ThreadId>>,
}

impl HeldClock {
    fn new() -> Self {
        Self {
            held: Mutex::new(None),
            read_on: Mutex::new(None),
        }
    }

    /// The next reading waits for the returned sender.
    fn hold(&self) -> Sender<()> {
        let (release, released) = channel();
        *self.held.lock_unpoisoned() = Some(released);
        release
    }

    fn read_on(&self) -> Option<ThreadId> {
        *self.read_on.lock_unpoisoned()
    }
}

impl Clock for HeldClock {
    fn now(&self) -> Timestamp {
        let held = self.held.lock_unpoisoned().take();
        if let Some(released) = held {
            *self.read_on.lock_unpoisoned() = Some(thread::current().id());
            // On the only async worker this would time out instead of being released.
            released.recv_timeout(PATIENCE).ok();
        }
        Timestamp::from_millis(1_000)
    }
}

fn handlers(clock: Arc<HeldClock>) -> RunHandlers {
    let runs_changed: Arc<dyn EventBus<RunsChanged>> =
        Arc::new(BroadcastEventBus::<RunsChanged>::default());
    let previews: Arc<dyn EventBus<PreviewEvent>> =
        Arc::new(BroadcastEventBus::<PreviewEvent>::default());
    RunHandlers::build(RunPorts {
        configurations: in_memory_run_configurations(),
        terminals: Arc::new(FakeTerminals::default()),
        probe: Arc::new(FakeProbe::default()),
        sources: Arc::new(FakeSources::default()),
        prompt: Arc::new(FakePrompt::default()),
        subagents: Arc::new(FakeSubagents),
        preview_host: Arc::new(FakeHost::default()),
        preview_files: Arc::new(FakePreviewFiles::default()),
        clock,
        events: RunEvents {
            runs_changed,
            previews,
        },
        refused_ports: vec![APP_PORT],
        port_wait: Duration::from_millis(200),
    })
}

/// Starts a run and returns its terminal id.
fn start_a_run(handlers: &RunHandlers) -> String {
    let project = projects::ProjectId::new().to_string();
    let key = handlers
        .save_run_configuration
        .handle(SaveRunConfigurationCommand {
            project_id: project.clone(),
            key: None,
            name: "check".to_owned(),
            command: "true".to_owned(),
            cwd: String::new(),
            env: Vec::new(),
            port: None,
            url_pattern: None,
        })
        .expect("saved")
        .key;
    handlers
        .start_run
        .handle(StartRunCommand {
            project_id: project,
            configuration_key: key,
            worktree: WORKTREE.to_owned(),
            session_id: SessionId::new().to_string(),
            subagent_id: None,
            cols: 80,
            rows: 24,
        })
        .expect("started")
        .terminal_id
        .expect("a terminal")
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_slow_exit_handler_runs_off_the_async_worker_and_does_not_delay_another_subscriber() {
    // One async worker: the test's own task. A handler run on it would block the test.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("a runtime");
    runtime.block_on(async {
        let clock = Arc::new(HeldClock::new());
        let handlers = handlers(clock.clone());
        let exits = BroadcastEventBus::<TerminalExited>::default();
        let mut another = exits.subscribe();
        handlers
            .start_event_handlers(&exits)
            .expect("started on the test's runtime");
        let terminal = start_a_run(&handlers);
        let release = clock.hold();
        let worker = thread::current().id();

        exits.publish(TerminalExited {
            terminal_id: TerminalId::parse(&terminal).expect("a terminal id"),
            session_id: SessionId::new(),
            exit_code: 0,
        });

        let delivered = another.recv().await;
        assert!(delivered.is_ok(), "the other subscriber got the exit");
        let deadline = Instant::now() + PATIENCE;
        while clock.read_on().is_none() && Instant::now() < deadline {
            tokio::task::yield_now().await;
        }
        let handled_on = clock
            .read_on()
            .expect("the handler ran while the test waited");
        assert_ne!(handled_on, worker, "the handler ran on the async worker");
        release.send(()).ok();
        assert!(eventually(TIMEOUT, || {
            handlers.list_runs.handle(ListRunsQuery {})[0].status == RunStatusView::Exited
        }));
    });
}
