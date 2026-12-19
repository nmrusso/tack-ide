//! The app's hook socket for these tests: a real `HookListener` on a scratch socket, a client
//! that writes frames like `tack-hook`, and the recorded provider payloads.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use test_support::unix::UnixStream;

use providers::ActivityReported;
use providers::wiring::{HookListener, activity_source};
use serde_json::{Value, json};
use sessions::SessionActivityFeed;
use shared::{BroadcastEventBus, EventBus, SystemClock};
use test_support::{ScratchDir, scratch_dir};

/// A listening hook socket and the sessions' feed over it.
pub struct HookSocket {
    pub listener: HookListener,
    pub feed: Arc<dyn SessionActivityFeed>,
    /// Kept so the socket's directory outlives the test.
    _dir: ScratchDir,
}

impl HookSocket {
    pub fn start() -> Self {
        let dir = scratch_dir();
        let bus: Arc<dyn EventBus<ActivityReported>> =
            Arc::new(BroadcastEventBus::<ActivityReported>::default());
        let listener = HookListener::start(
            dir.path().join("tack-ide").join("hooks.sock"),
            Arc::new(SystemClock),
            bus.clone(),
        )
        .expect("listener started");
        let feed = sessions::wiring::session_activity_feed(activity_source(bus));
        Self {
            listener,
            feed,
            _dir: dir,
        }
    }

    pub fn socket(&self) -> &Path {
        self.listener.socket_path()
    }

    /// Sends `payload` as `provider`'s activity of the app session `session_id`.
    pub fn send(&self, provider: &str, session_id: &str, payload: &Value) {
        let body =
            json!({ "v": 1, "provider": provider, "session_id": session_id, "payload": payload })
                .to_string();
        let mut frame = u32::try_from(body.len())
            .expect("small frame")
            .to_be_bytes()
            .to_vec();
        frame.extend_from_slice(body.as_bytes());
        let mut stream = UnixStream::connect(self.socket()).expect("connect");
        stream.write_all(&frame).expect("write");
    }
}

/// A recorded payload of `claude 2.1.346` (`crates/providers/tests/fixtures/claude-2.1.346`).
pub fn claude(name: &str) -> Value {
    fixture("claude-2.1.346", name)
}

/// A payload of `codex 0.169.0` (`crates/providers/tests/fixtures/codex-0.169.0`).
pub fn codex(name: &str) -> Value {
    fixture("codex-0.169.0", name)
}

fn fixture(version_dir: &str, name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../providers/tests/fixtures")
        .join(version_dir)
        .join(format!("{name}.json"));
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
}
