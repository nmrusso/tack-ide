//! `tack-hook` end to end: the real binary, fed a hook payload on stdin (Claude) or as its last
//! argument (Codex `notify`), against a fake listener (a plain Unix socket in the test, a named
//! pipe on Windows) and against the app's real `HookListener`.
//!
//! On Windows the hook's write ends once the app read it (a pipe holds little), so the fake app
//! reads while the hook runs, as the app does.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod support;

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use providers::wiring::HookListener;
use providers::{ActivityReported, ClaudeHook, CodexNotification, ProviderActivity};
use serde_json::{Value, json};
use shared::{BroadcastEventBus, EventBus, FixedClock, Timestamp};
use test_support::{FakeHookApp, TIMEOUT, next_event};

use crate::support::{accept_hook, fake_app, read_frame, scratch, socket_in};

const SESSION_ID: &str = "0190aaaa-0000-7000-8000-000000000001";

fn stop_payload() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/providers/tests/fixtures/claude-2.1.346/stop.json");
    serde_json::from_str(&fs::read_to_string(path).expect("fixture")).expect("json")
}

/// The longest budget (`TACK_HOOK_BUDGET_MS`, at most 10 s), as long as `TIMEOUT`: a hook that
/// waited for it would fail the test, and a slow one (a loaded machine) never runs out of it.
const LONG_BUDGET: (&str, &str) = ("TACK_HOOK_BUDGET_MS", "10000");

/// Runs the hook with `stdin` and the given environment (nothing inherited but `PATH`).
fn run_hook(stdin: &[u8], env: &[(&str, &str)]) -> (Output, Duration) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_tack-hook"));
    command
        .arg("claude")
        .env_clear()
        .envs(env.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let started = Instant::now();
    let mut child = command.spawn().expect("hook starts");
    // A hook that gave up early may have closed its stdin already.
    child.stdin.take().expect("stdin").write_all(stdin).ok();
    let output = child.wait_with_output().expect("hook ends");
    (output, started.elapsed())
}

fn assert_silent_success(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "always exits 0");
    assert!(output.stdout.is_empty(), "stdout: {:?}", output.stdout);
    assert!(output.stderr.is_empty(), "stderr: {:?}", output.stderr);
}

/// Whether nothing connects to `app` for a while.
pub fn nothing_connects(app: &FakeHookApp) -> bool {
    app.accept_within(Duration::from_millis(300)).is_none()
}

/// Reads one frame from the next connection.
pub fn receive_frame(app: &FakeHookApp) -> Value {
    read_frame(&mut accept_hook(app))
}

/// The frame of the next connection, read on a thread of its own while the hook runs.
fn receiving(app: FakeHookApp) -> JoinHandle<Value> {
    thread::spawn(move || receive_frame(&app))
}

#[test]
fn forwards_the_payload_tagged_with_its_session_to_the_given_socket() {
    let dir = scratch();
    let socket = socket_in(&dir);
    let frame = receiving(fake_app(&socket));
    let payload = stop_payload();

    let (output, _) = run_hook(
        payload.to_string().as_bytes(),
        &[
            ("TACK_SESSION_ID", SESSION_ID),
            ("TACK_HOOK_SOCKET", socket.to_str().expect("utf-8")),
        ],
    );

    assert_silent_success(&output);
    let mut frame = frame.join().expect("frame");
    let fired = frame
        .as_object_mut()
        .and_then(|envelope| envelope.remove("fired"))
        .expect("stamped with when the hook fired");
    assert_eq!(
        frame,
        json!({ "v": 1, "provider": "claude", "session_id": SESSION_ID, "payload": payload })
    );
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after 1970")
        .as_millis();
    let at_ms = u128::from(fired["at_ms"].as_u64().expect("wall-clock ms"));
    assert!(
        at_ms <= now_ms && now_ms - at_ms < 10_000,
        "fired {at_ms}, now {now_ms}"
    );
    assert!(
        fired["seq"].as_u64().expect("seq") < 1_000_000,
        "within its millisecond"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: Windows has no default pipe (the app names a new one each start)"
)]
fn without_a_socket_variable_it_uses_the_runtime_dir() {
    let dir = scratch();
    let frame = receiving(fake_app(&dir.path().join("tack-ide").join("hooks.sock")));

    let (output, _) = run_hook(
        stop_payload().to_string().as_bytes(),
        &[
            ("TACK_SESSION_ID", SESSION_ID),
            ("XDG_RUNTIME_DIR", dir.path().to_str().expect("utf-8")),
        ],
    );

    assert_silent_success(&output);
    assert_eq!(frame.join().expect("frame")["session_id"], SESSION_ID);
}

#[test]
#[cfg_attr(unix, ignore = "Windows only: a Unix socket has a default path")]
fn without_a_socket_variable_it_sends_nothing() {
    let dir = scratch();
    let socket = socket_in(&dir);
    let app = fake_app(&socket);

    let (output, elapsed) = run_hook(
        stop_payload().to_string().as_bytes(),
        &[("TACK_SESSION_ID", SESSION_ID)],
    );

    assert_silent_success(&output);
    assert!(elapsed < TIMEOUT, "took {elapsed:?}");
    assert!(nothing_connects(&app));
}

#[test]
fn an_oversized_payload_loses_the_tool_output_but_still_arrives() {
    let dir = scratch();
    let socket = socket_in(&dir);
    let reader = receiving(fake_app(&socket));
    let payload = json!({
        "hook_event_name": "PostToolUse",
        "tool_name": "Read",
        "tool_response": { "content": "x".repeat(9 * 1024 * 1024) },
    });

    let (output, _) = run_hook(
        payload.to_string().as_bytes(),
        &[
            ("TACK_SESSION_ID", SESSION_ID),
            ("TACK_HOOK_SOCKET", socket.to_str().expect("utf-8")),
            // Trimming 9 MiB is slow on a loaded machine: past the default budget the hook
            // would give up without connecting. This test is about the trimming, not the budget.
            LONG_BUDGET,
        ],
    );

    assert_silent_success(&output);
    let envelope = reader.join().expect("frame");
    assert_eq!(envelope["payload"]["tool_name"], "Read");
    assert_eq!(envelope["payload"]["tool_response"], Value::Null);
}

#[test]
fn with_no_listener_it_exits_at_once() {
    let dir = scratch();
    let socket = socket_in(&dir);

    let (output, elapsed) = run_hook(
        stop_payload().to_string().as_bytes(),
        &[
            ("TACK_SESSION_ID", SESSION_ID),
            ("TACK_HOOK_SOCKET", socket.to_str().expect("utf-8")),
            LONG_BUDGET,
        ],
    );

    assert_silent_success(&output);
    assert!(elapsed < TIMEOUT, "took {elapsed:?}");
}

#[test]
fn a_listener_that_never_reads_cannot_hold_it_past_its_budget() {
    let dir = scratch();
    let socket = socket_in(&dir);
    // Bound but never accepted nor read: the write blocks once the socket buffer is full.
    let _listener = fake_app(&socket);
    let payload = json!({ "hook_event_name": "Stop", "padding": "x".repeat(4 * 1024 * 1024) });

    let (output, elapsed) = run_hook(
        payload.to_string().as_bytes(),
        &[
            ("TACK_SESSION_ID", SESSION_ID),
            ("TACK_HOOK_SOCKET", socket.to_str().expect("utf-8")),
        ],
    );

    assert_silent_success(&output);
    assert!(elapsed < Duration::from_secs(4), "took {elapsed:?}");
}

#[test]
fn stdin_that_never_ends_cannot_hold_it_past_its_budget() {
    let dir = scratch();
    let socket = socket_in(&dir);
    let _listener = fake_app(&socket);
    let mut child = Command::new(env!("CARGO_BIN_EXE_tack-hook"))
        .arg("claude")
        .env_clear()
        .env("TACK_SESSION_ID", SESSION_ID)
        .env("TACK_HOOK_SOCKET", &socket)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("hook starts");
    let started = Instant::now();
    let _open_stdin = child.stdin.take();

    let output = child.wait_with_output().expect("hook ends");

    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    assert!(started.elapsed() < Duration::from_secs(4));
}

#[test]
fn without_a_session_or_with_bad_json_it_sends_nothing() {
    let dir = scratch();
    let socket = socket_in(&dir);
    let listener = fake_app(&socket);
    let socket_var = ("TACK_HOOK_SOCKET", socket.to_str().expect("utf-8"));

    let (no_session, _) = run_hook(stop_payload().to_string().as_bytes(), &[socket_var]);
    let (bad_json, _) = run_hook(b"{not json", &[("TACK_SESSION_ID", SESSION_ID), socket_var]);

    assert_silent_success(&no_session);
    assert_silent_success(&bad_json);
    assert!(nothing_connects(&listener), "nothing connected");
}

#[test]
fn reaches_the_apps_listener_as_typed_activity() {
    let dir = scratch();
    let socket = socket_in(&dir);
    let bus: Arc<dyn EventBus<ActivityReported>> =
        Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let mut events = bus.subscribe();
    let listener = HookListener::start(
        socket.clone(),
        Arc::new(FixedClock::new(Timestamp::from_millis(0))),
        bus,
    )
    .expect("listener");

    let (output, _) = run_hook(
        stop_payload().to_string().as_bytes(),
        &[
            ("TACK_SESSION_ID", SESSION_ID),
            ("TACK_HOOK_SOCKET", socket.to_str().expect("utf-8")),
        ],
    );

    assert_silent_success(&output);
    let event = next_event(&mut events, TIMEOUT).expect("no activity");
    assert_eq!(event.session_id.to_string(), SESSION_ID);
    let ProviderActivity::Claude(claude) = event.activity else {
        panic!("not a Claude activity");
    };
    assert!(matches!(claude.hook, ClaudeHook::Stop { .. }));
    listener.stop();
}

fn turn_complete_payload() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/providers/tests/fixtures/codex-0.169.0/agent_turn_complete.json");
    serde_json::from_str(&fs::read_to_string(path).expect("fixture")).expect("json")
}

/// Runs the hook as Codex's `notify` does: `tack-hook codex '<json>'`, stdin left open (Codex
/// does not write to it) so a hook that read it would hang until its budget.
fn run_codex_hook(args: &[&str], env: &[(&str, &str)]) -> (Output, Duration) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_tack-hook"));
    command
        .arg("codex")
        .args(args)
        .env_clear()
        .envs(env.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let started = Instant::now();
    let mut child = command.spawn().expect("hook starts");
    let stdin = child.stdin.take();
    let output = child.wait_with_output().expect("hook ends");
    drop(stdin);
    (output, started.elapsed())
}

#[test]
fn for_codex_it_forwards_the_json_of_its_last_argument_without_reading_stdin() {
    let dir = scratch();
    let socket = socket_in(&dir);
    let frame = receiving(fake_app(&socket));
    let payload = turn_complete_payload();

    let (output, elapsed) = run_codex_hook(
        &[&payload.to_string()],
        &[
            ("TACK_SESSION_ID", SESSION_ID),
            ("TACK_HOOK_SOCKET", socket.to_str().expect("utf-8")),
            LONG_BUDGET,
        ],
    );

    assert_silent_success(&output);
    assert!(elapsed < TIMEOUT, "took {elapsed:?}");
    let mut frame = frame.join().expect("frame");
    assert!(
        frame
            .as_object_mut()
            .and_then(|envelope| envelope.remove("fired"))
            .is_some()
    );
    assert_eq!(
        frame,
        json!({ "v": 1, "provider": "codex", "session_id": SESSION_ID, "payload": payload })
    );
}

#[test]
fn for_codex_without_json_it_sends_nothing() {
    let dir = scratch();
    let socket = socket_in(&dir);
    let listener = fake_app(&socket);
    let env = [
        ("TACK_SESSION_ID", SESSION_ID),
        ("TACK_HOOK_SOCKET", socket.to_str().expect("utf-8")),
    ];

    for args in [&[][..], &["not json"][..]] {
        let (output, _) = run_codex_hook(args, &env);
        assert_silent_success(&output);
    }

    assert!(nothing_connects(&listener), "nothing connected");
}

#[test]
fn a_codex_notification_reaches_the_apps_listener_as_typed_activity() {
    let dir = scratch();
    let socket = socket_in(&dir);
    let bus: Arc<dyn EventBus<ActivityReported>> =
        Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let mut events = bus.subscribe();
    let listener = HookListener::start(
        socket.clone(),
        Arc::new(FixedClock::new(Timestamp::from_millis(0))),
        bus,
    )
    .expect("listener");

    let (output, _) = run_codex_hook(
        &[&turn_complete_payload().to_string()],
        &[
            ("TACK_SESSION_ID", SESSION_ID),
            ("TACK_HOOK_SOCKET", socket.to_str().expect("utf-8")),
        ],
    );

    assert_silent_success(&output);
    let event = next_event(&mut events, TIMEOUT).expect("no activity");
    assert_eq!(event.session_id.to_string(), SESSION_ID);
    let ProviderActivity::Codex(codex) = event.activity else {
        panic!("not a Codex activity");
    };
    assert!(matches!(
        codex.notification,
        CodexNotification::AgentTurnComplete { .. }
    ));
    listener.stop();
}
