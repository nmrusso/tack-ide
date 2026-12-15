use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use resources::wiring::{ResourceHandlers, ResourcePorts};
use resources::{
    ProcessInfo, ProcessSnapshot, ProcessStats, ResourceError, ResourceOwners,
    ResourceUsageSampled, SessionProcess, TerminalProcess,
};
use shared::{BroadcastEventBus, EventBus, EventSubscription, FixedClock};
use test_support::{drain, fixed_clock};

pub const APP: u32 = 10;
/// How long the fake system had been up when the test started.
const BOOTED_MS: u64 = 1_000_000;

/// What happens while the next snapshot is taken.
type DuringSnapshot = Box<dyn FnOnce() + Send>;

/// A system whose processes, uptime and PSS are what the test says.
#[derive(Default)]
pub struct FakeStats {
    uptime_ms: Mutex<u64>,
    processes: Mutex<HashMap<u32, ProcessInfo>>,
    pss: Mutex<HashMap<u32, u64>>,
    unavailable: Mutex<bool>,
    /// Snapshots fail reading the process table with this I/O error kind.
    unreadable: Mutex<Option<io::ErrorKind>>,
    during_next_snapshot: Mutex<Option<DuringSnapshot>>,
    pub snapshots: Mutex<usize>,
}

impl FakeStats {
    /// Starts (or replaces) `pid` now, under `parent`, in `session`'s process session, with
    /// `cpu` ticks so far (100 a second) and `rss` bytes.
    pub fn run(&self, pid: u32, parent: u32, session: u32, name: &str, cpu: u64, rss: u64) {
        let start_ticks = (BOOTED_MS + *self.uptime_ms.lock().expect("lock")) / 10;
        self.processes.lock().expect("lock").insert(
            pid,
            ProcessInfo {
                pid,
                parent_pid: parent,
                session_id: session,
                name: name.to_owned(),
                start_ticks,
                cpu_ticks: cpu,
                resident_bytes: rss,
            },
        );
    }

    /// `pid` used `ticks` more CPU ticks.
    pub fn burn(&self, pid: u32, ticks: u64) {
        if let Some(process) = self.processes.lock().expect("lock").get_mut(&pid) {
            process.cpu_ticks += ticks;
        }
    }

    pub fn end(&self, pid: u32) {
        self.processes.lock().expect("lock").remove(&pid);
    }

    pub fn set_pss(&self, pid: u32, bytes: u64) {
        self.pss.lock().expect("lock").insert(pid, bytes);
    }

    /// The system's clock moves on (uptime).
    pub fn pass(&self, by: Duration) {
        *self.uptime_ms.lock().expect("lock") += u64::try_from(by.as_millis()).expect("ms");
    }

    pub fn make_unavailable(&self) {
        *self.unavailable.lock().expect("lock") = true;
    }

    /// Snapshots fail as if `/proc` could not be listed (an I/O error of `kind`).
    pub fn make_unreadable(&self, kind: io::ErrorKind) {
        *self.unreadable.lock().expect("lock") = Some(kind);
    }

    pub fn snapshots(&self) -> usize {
        *self.snapshots.lock().expect("lock")
    }

    /// Runs `action` while the next snapshot is taken (something the user does mid-sample).
    pub fn during_next_snapshot(&self, action: impl FnOnce() + Send + 'static) {
        *self.during_next_snapshot.lock().expect("lock") = Some(Box::new(action));
    }
}

impl ProcessStats for FakeStats {
    fn snapshot(&self) -> Result<ProcessSnapshot, ResourceError> {
        *self.snapshots.lock().expect("lock") += 1;
        let during = self.during_next_snapshot.lock().expect("lock").take();
        if let Some(action) = during {
            action();
        }
        if *self.unavailable.lock().expect("lock") {
            return Err(ResourceError::Unavailable("no /proc".to_owned()));
        }
        let unreadable = *self.unreadable.lock().expect("lock");
        if let Some(kind) = unreadable {
            return Err(ResourceError::Unreadable {
                path: "/proc".to_owned(),
                source: io::Error::new(kind, "the process table is gone"),
            });
        }
        Ok(ProcessSnapshot::new(
            Duration::from_millis(BOOTED_MS + *self.uptime_ms.lock().expect("lock")),
            100,
            8,
            self.processes.lock().expect("lock").values().cloned(),
        ))
    }

    fn proportional_memory(&self, pid: u32) -> Option<u64> {
        self.pss.lock().expect("lock").get(&pid).copied()
    }

    fn own_pid(&self) -> u32 {
        APP
    }
}

/// Open sessions and running terminals as the test says.
#[derive(Default)]
pub struct FakeOwners {
    pub sessions: Mutex<Vec<SessionProcess>>,
    pub terminals: Mutex<Vec<TerminalProcess>>,
}

impl FakeOwners {
    pub fn session(&self, id: &str, name: &str, project: Option<&str>, pid: Option<u32>) {
        self.sessions.lock().expect("lock").push(SessionProcess {
            session_id: id.to_owned(),
            name: name.to_owned(),
            provider: "claude".to_owned(),
            project_name: project.map(str::to_owned),
            pid,
        });
    }

    pub fn terminal(&self, id: &str, session: &str, pid: u32) {
        self.terminals.lock().expect("lock").push(TerminalProcess {
            terminal_id: id.to_owned(),
            session_id: session.to_owned(),
            pid,
        });
    }
}

impl ResourceOwners for FakeOwners {
    fn sessions(&self) -> Vec<SessionProcess> {
        self.sessions.lock().expect("lock").clone()
    }

    fn terminals(&self) -> Vec<TerminalProcess> {
        self.terminals.lock().expect("lock").clone()
    }
}

pub struct Fixture {
    pub stats: Arc<FakeStats>,
    pub owners: Arc<FakeOwners>,
    pub clock: Arc<FixedClock>,
    pub handlers: ResourceHandlers,
    pub sampled: EventSubscription<ResourceUsageSampled>,
}

impl Fixture {
    /// Time passes for the app's clock and the system's alike.
    pub fn pass(&self, by: Duration) {
        self.clock.advance(by);
        self.stats.pass(by);
    }

    /// Every sample published so far.
    pub fn published(&mut self) -> Vec<ResourceUsageSampled> {
        drain(&mut self.sampled)
    }
}

/// The app (10) with its webview (11); session "a" (CLI 20, its own process session) with an
/// MCP server (21); session "b" (CLI 30); nothing measured yet.
pub fn fixture() -> Fixture {
    let stats = Arc::new(FakeStats::default());
    stats.run(1, 0, 1, "systemd", 0, 0);
    stats.run(APP, 1, APP, "tack-ide", 0, 300);
    stats.run(11, APP, APP, "WebKitWebProces", 0, 200);
    stats.run(20, APP, 20, "claude", 0, 400);
    stats.run(21, 20, 20, "node", 0, 100);
    stats.run(30, APP, 30, "codex", 0, 50);
    let owners = Arc::new(FakeOwners::default());
    owners.session("a", "api", Some("acme"), Some(20));
    owners.session("b", "web", Some("acme"), Some(30));
    owners.terminal("t-a", "a", 20);
    owners.terminal("t-b", "b", 30);
    let clock = fixed_clock(1_000);
    let bus = Arc::new(BroadcastEventBus::<ResourceUsageSampled>::default());
    let sampled = bus.subscribe();
    let handlers = ResourceHandlers::build(ResourcePorts {
        stats: stats.clone(),
        owners: owners.clone(),
        clock: clock.clone(),
        sampled: bus,
    });
    Fixture {
        stats,
        owners,
        clock,
        handlers,
        sampled,
    }
}
