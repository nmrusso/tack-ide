//! Helpers for the hook listener tests: a private scratch dir for the socket (a pipe of its own on
//! Windows), a client that speaks the hook wire protocol, and waiting on the activity bus without
//! an async runtime.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use providers::ActivityReported;
use providers::wiring::{HookListener, HookListenerRules};
use serde_json::{Value, json};
use shared::{BroadcastEventBus, EventBus, EventSubscription, FixedClock, Timestamp};
use test_support::{HookStream, ScratchDir, TIMEOUT, hook_socket_dir, hook_socket_in};

pub const SESSION_ID: &str = "0190aaaa-0000-7000-8000-000000000001";
pub const NOW: Timestamp = Timestamp::from_millis(1_765_000_000_000);

/// A scratch directory with a short path (socket paths are limited to ~108 bytes).
pub fn socket_dir() -> ScratchDir {
    hook_socket_dir()
}

/// Where the listener's socket goes in `dir`: inside a directory the listener creates (on
/// Windows, a pipe of its own).
pub fn socket_path(dir: &ScratchDir) -> PathBuf {
    hook_socket_in(dir.path())
}

/// A listener on a scratch socket with its bus subscribed.
pub struct Listening {
    /// Kept so the socket's directory outlives the test.
    pub _dir: ScratchDir,
    pub listener: HookListener,
    pub events: EventSubscription<ActivityReported>,
}

pub fn listening() -> Listening {
    listening_with(HookListenerRules::default())
}

/// `listening` with other rules than the app's.
pub fn listening_with(rules: HookListenerRules) -> Listening {
    let dir = socket_dir();
    let bus: Arc<dyn EventBus<ActivityReported>> =
        Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let events = bus.subscribe();
    let clock = Arc::new(FixedClock::new(NOW));
    let listener = HookListener::start_with_rules(socket_path(&dir), clock, bus, rules)
        .expect("listener started");
    Listening {
        _dir: dir,
        listener,
        events,
    }
}

/// The envelope `tack-hook` sends: protocol version, provider, the app session, the payload.
pub fn envelope(payload: Value) -> Value {
    provider_envelope("claude", payload)
}

/// `envelope` for another provider (`codex`).
pub fn provider_envelope(provider: &str, payload: Value) -> Value {
    json!({ "v": 1, "provider": provider, "session_id": SESSION_ID, "payload": payload })
}

/// One frame: the body's length as a big-endian `u32`, then the body.
pub fn frame(body: &[u8]) -> Vec<u8> {
    let mut bytes = u32::try_from(body.len())
        .expect("small body")
        .to_be_bytes()
        .to_vec();
    bytes.extend_from_slice(body);
    bytes
}

/// Connects, writes `bytes` and closes, as `tack-hook` does.
pub fn send_bytes(socket: &Path, bytes: &[u8]) {
    let mut stream = HookStream::connect(socket).expect("connect");
    stream.write_all(bytes).expect("write");
}

pub fn send(socket: &Path, envelope: &Value) {
    send_bytes(socket, &frame(envelope.to_string().as_bytes()));
}

/// A recorded payload of `claude 2.1.346` (`tests/fixtures/claude-2.1.346/<name>.json`).
pub fn fixture(name: &str) -> Value {
    fixture_of("claude-2.1.346", name)
}

/// A payload of `codex 0.169.0` (`tests/fixtures/codex-0.169.0/<name>.json`).
pub fn codex_fixture(name: &str) -> Value {
    fixture_of("codex-0.169.0", name)
}

fn fixture_of(version_dir: &str, name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(version_dir)
        .join(format!("{name}.json"));
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
}

/// The next event (waiting up to `TIMEOUT`).
pub fn next_event(events: &mut EventSubscription<ActivityReported>) -> ActivityReported {
    test_support::next_event(events, TIMEOUT).expect("no activity within the timeout")
}

/// Asserts nothing else was published (after a short grace period).
pub fn assert_no_more_events(events: &mut EventSubscription<ActivityReported>) {
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(events.try_recv().expect("bus open"), None);
}
