use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, ThreadId};
use std::time::Duration;

use agents::AgentEvent;
use changes::wiring::{FakeGit, FakeGitStateWatcher};
use pulls::wiring::{PullHandlers, PullPorts};
use pulls::{PullRequestChanged, WorkLocation, WorkLocations};
use sessions::{SessionEvent, SessionId, SessionLocationChanged, SessionName, SessionRenamed};
use shared::{BroadcastEventBus, EventBus, FixedClock, Timestamp};

use crate::fakes::FakeHost;

const PATIENCE: Duration = Duration::from_secs(5);

/// Where work happens: nowhere. Records each time it is asked (once per sync): on which thread,
/// and, when held, whether the test answered before `PATIENCE` passed.
#[derive(Default)]
struct CountingLocations {
    asked: Mutex<Vec<Asked>>,
    held: Mutex<Option<Receiver<()>>>,
}

#[derive(Debug, Clone, Copy)]
struct Asked {
    thread: ThreadId,
    answered: bool,
}

impl CountingLocations {
    fn syncs(&self) -> usize {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    fn asked(&self) -> Vec<Asked> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Holds the next syncs until the returned sender answers (or `PATIENCE` passes).
    fn hold(&self) -> mpsc::Sender<()> {
        let (answer, answered) = mpsc::channel();
        *self.held.lock().unwrap_or_else(PoisonError::into_inner) = Some(answered);
        answer
    }
}

impl WorkLocations for CountingLocations {
    fn locations(&self) -> Vec<WorkLocation> {
        let answered = self
            .held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_none_or(|answer| answer.recv_timeout(PATIENCE).is_ok());
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Asked {
                thread: thread::current().id(),
                answered,
            });
        Vec::new()
    }
}

struct Module {
    locations: Arc<CountingLocations>,
    sessions: BroadcastEventBus<SessionEvent>,
    _agents: BroadcastEventBus<AgentEvent>,
}

/// The module on fakes, its event handlers started on the current runtime.
fn started() -> Module {
    let locations = Arc::new(CountingLocations::default());
    let handlers = PullHandlers::build(PullPorts {
        host: Arc::new(FakeHost::default()),
        git: Arc::new(FakeGit::default()),
        watcher: Arc::new(FakeGitStateWatcher::default()),
        locations: locations.clone(),
        clock: Arc::new(FixedClock::new(Timestamp::from_millis(1_000))),
        changed: Arc::new(BroadcastEventBus::<PullRequestChanged>::default()),
    });
    let sessions = BroadcastEventBus::<SessionEvent>::default();
    let agents = BroadcastEventBus::<AgentEvent>::default();
    handlers
        .start_event_handlers(&sessions, &agents)
        .expect("started on the test's runtime");
    Module {
        locations,
        sessions,
        _agents: agents,
    }
}

fn moved(cwd: &str) -> SessionEvent {
    SessionEvent::LocationChanged(SessionLocationChanged {
        session_id: SessionId::new(),
        cwd: PathBuf::from(cwd),
    })
}

fn renamed() -> SessionEvent {
    SessionEvent::Renamed(SessionRenamed {
        session_id: SessionId::new(),
        name: SessionName::new("review").expect("a valid name"),
    })
}

/// Lets the subscribers run until `syncs` syncs happened (false if they did not in time).
async fn synced(locations: &CountingLocations, syncs: usize) -> bool {
    tokio::time::timeout(PATIENCE, async {
        while locations.syncs() < syncs {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .is_ok()
}

#[tokio::test]
async fn a_burst_of_session_events_is_one_sync() {
    let module = started();

    // On the test's single-threaded runtime the subscriber runs only once the test awaits: the
    // whole burst is waiting by then.
    for cwd in ["/work/a", "/work/b", "/work/c"] {
        module.sessions.publish(moved(cwd));
    }
    module.sessions.publish(renamed());

    assert!(synced(&module.locations, 1).await, "never synced");
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(module.locations.syncs(), 1);
}

#[tokio::test]
async fn a_burst_that_moves_no_work_syncs_nothing() {
    let module = started();

    module.sessions.publish(renamed());
    module.sessions.publish(renamed());
    tokio::time::sleep(Duration::from_millis(50)).await;
    module.sessions.publish(moved("/work/a"));

    assert!(synced(&module.locations, 1).await, "never synced");
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(module.locations.syncs(), 1);
}

#[tokio::test]
async fn a_slow_sync_runs_off_the_async_workers() {
    let module = started();
    let worker = thread::current().id();
    let answer = module.locations.hold();

    module.sessions.publish(moved("/work/a"));
    // The sync blocks until this test (on the only async worker) answers: run on this worker, it
    // would time out instead.
    tokio::time::sleep(Duration::from_millis(20)).await;
    answer.send(()).ok();

    assert!(synced(&module.locations, 1).await, "never synced");
    let asked = module.locations.asked()[0];
    assert!(asked.answered, "the async worker was blocked by the sync");
    assert_ne!(asked.thread, worker);
}
