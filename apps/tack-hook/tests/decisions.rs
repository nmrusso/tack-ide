//! `tack-hook` on a Claude `PermissionRequest` (TECHNICAL.md §3.5 Provider): it sends the frame
//! with a `request_id`, keeps the connection open and waits (bounded) for the app's reply; a
//! decision is printed as the hook's output for Claude, anything else (no app, no reply, the app
//! gone, a reply for another request, no decision) ends it silently so the CLI's own prompt —
//! already on screen, or shown then — answers.

// The hook speaks over a Unix socket, which does not compile on Windows: Unix only until
// Windows has a hook transport of its own.
#![cfg(unix)]
#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers outside `#[test]` fns fail loudly on unexpected shapes"
)]

mod support;

use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use providers::wiring::HookListener;
use providers::{
    ActivityReported, ClaudeHook, HookRequestId, HookWaitEnd, PermissionDecision, ProviderActivity,
};
use serde_json::{Value, json};
use shared::{BroadcastEventBus, EventBus, EventSubscription, FixedClock, Timestamp};
use test_support::{TIMEOUT, next_event};

use crate::support::accept_hook;

const SESSION_ID: &str = "0190aaaa-0000-7000-8000-000000000001";

struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .subsec_nanos();
        let path = PathBuf::from("/tmp").join(format!(
            "tack-hd-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("scratch");
        Self(path)
    }

    fn socket(&self) -> PathBuf {
        self.0.join("hooks.sock")
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn permission_request() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/providers/tests/fixtures/claude-2.1.346/permission_request.json");
    serde_json::from_str(&fs::read_to_string(path).expect("fixture")).expect("json")
}

/// Starts the hook on `payload`, with the session, the socket and (optionally) a short wait for
/// the decision; stdin is written and closed.
fn spawn_hook(payload: &Value, socket: &Path, decision_wait_ms: Option<u64>) -> Child {
    let mut command = Command::new(env!("CARGO_BIN_EXE_tack-hook"));
    command
        .arg("claude")
        .env_clear()
        .env("TACK_SESSION_ID", SESSION_ID)
        .env("TACK_HOOK_SOCKET", socket)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(wait) = decision_wait_ms {
        command.env("TACK_HOOK_DECISION_WAIT_MS", wait.to_string());
    }
    let mut child = command.spawn().expect("hook starts");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(payload.to_string().as_bytes())
        .ok();
    child
}

fn finish(child: Child) -> (Output, Duration) {
    let started = Instant::now();
    let output = child.wait_with_output().expect("hook ends");
    (output, started.elapsed())
}

fn assert_silent_success(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "always exits 0");
    assert!(
        output.stdout.is_empty(),
        "stdout: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(output.stderr.is_empty(), "stderr: {:?}", output.stderr);
}

/// Accepts the hook and reads its frame; the connection stays open.
fn accept_request(listener: &UnixListener) -> (UnixStream, Value) {
    let mut stream = accept_hook(listener);
    // macOS refuses the option once the hook closed its end: then a read never blocks.
    stream.set_read_timeout(Some(TIMEOUT)).ok();
    let envelope = read_frame(&mut stream);
    (stream, envelope)
}

fn read_frame(stream: &mut UnixStream) -> Value {
    let mut length = [0_u8; 4];
    stream.read_exact(&mut length).expect("length");
    let mut body = vec![0_u8; u32::from_be_bytes(length) as usize];
    stream.read_exact(&mut body).expect("body");
    serde_json::from_slice(&body).expect("JSON frame")
}

fn write_reply(stream: &mut UnixStream, reply: &Value) {
    let body = reply.to_string().into_bytes();
    let length = u32::try_from(body.len()).expect("small");
    stream.write_all(&length.to_be_bytes()).expect("length");
    stream.write_all(&body).expect("body");
}

#[test]
fn a_permission_request_waits_for_the_apps_decision_and_hands_it_to_claude() {
    let dir = ScratchDir::new();
    let listener = UnixListener::bind(dir.socket()).expect("fake app");
    let hook = spawn_hook(&permission_request(), &dir.socket(), None);

    let (mut stream, envelope) = accept_request(&listener);
    let request_id = envelope["request_id"]
        .as_str()
        .expect("the frame names its request")
        .to_owned();
    assert!(HookRequestId::parse(&request_id).is_some(), "{request_id}");
    assert_eq!(envelope["payload"], permission_request());
    let decision = json!({ "behavior": "allow", "updatedPermissions": [{ "type": "addRules" }] });
    write_reply(
        &mut stream,
        &json!({ "v": 1, "request_id": request_id, "decision": decision }),
    );
    let (output, _) = finish(hook);

    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let printed: Value = serde_json::from_slice(&output.stdout).expect("JSON on stdout");
    assert_eq!(
        printed,
        json!({
            "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": decision }
        })
    );
}

#[test]
fn no_decision_from_the_app_leaves_the_prompt_to_the_terminal() {
    let dir = ScratchDir::new();
    let listener = UnixListener::bind(dir.socket()).expect("fake app");
    let hook = spawn_hook(&permission_request(), &dir.socket(), None);

    let (mut stream, envelope) = accept_request(&listener);
    write_reply(
        &mut stream,
        &json!({ "v": 1, "request_id": envelope["request_id"], "decision": null }),
    );
    let (output, elapsed) = finish(hook);

    assert_silent_success(&output);
    assert!(elapsed < Duration::from_secs(2), "took {elapsed:?}");
}

#[test]
fn a_reply_for_another_request_is_not_taken() {
    let dir = ScratchDir::new();
    let listener = UnixListener::bind(dir.socket()).expect("fake app");
    let hook = spawn_hook(&permission_request(), &dir.socket(), None);

    let (mut stream, _) = accept_request(&listener);
    write_reply(
        &mut stream,
        &json!({ "v": 1, "request_id": "someone-else", "decision": { "behavior": "allow" } }),
    );
    drop(stream);

    assert_silent_success(&finish(hook).0);
}

#[test]
fn an_app_that_never_answers_is_waited_for_only_so_long() {
    let dir = ScratchDir::new();
    let listener = UnixListener::bind(dir.socket()).expect("fake app");
    let hook = spawn_hook(&permission_request(), &dir.socket(), Some(300));

    let (mut stream, envelope) = accept_request(&listener);
    let (output, elapsed) = finish(hook);

    assert_silent_success(&output);
    assert!(elapsed < Duration::from_secs(3), "took {elapsed:?}");
    // A killed hook could not have said it: that is how the app tells them apart.
    assert_eq!(
        read_frame(&mut stream),
        json!({ "v": 1, "request_id": envelope["request_id"], "wait_over": true })
    );
}

#[test]
fn an_app_that_goes_away_releases_the_hook_at_once() {
    let dir = ScratchDir::new();
    let listener = UnixListener::bind(dir.socket()).expect("fake app");
    let hook = spawn_hook(&permission_request(), &dir.socket(), None);

    let (stream, _) = accept_request(&listener);
    drop(stream);
    let (output, elapsed) = finish(hook);

    assert_silent_success(&output);
    assert!(elapsed < Duration::from_secs(2), "took {elapsed:?}");
}

#[test]
fn without_the_app_a_permission_request_ends_at_once() {
    let dir = ScratchDir::new();

    let (output, elapsed) = finish(spawn_hook(
        &permission_request(),
        &dir.0.join("nobody.sock"),
        None,
    ));

    assert_silent_success(&output);
    assert!(elapsed < Duration::from_secs(1), "took {elapsed:?}");
}

#[test]
fn other_hooks_name_no_request_and_do_not_wait() {
    let dir = ScratchDir::new();
    let listener = UnixListener::bind(dir.socket()).expect("fake app");
    let mut stop = permission_request();
    stop["hook_event_name"] = json!("Stop");
    let hook = spawn_hook(&stop, &dir.socket(), None);

    let (_stream, envelope) = accept_request(&listener);
    let (output, elapsed) = finish(hook);

    assert_silent_success(&output);
    assert!(envelope.get("request_id").is_none(), "{envelope}");
    assert!(elapsed < Duration::from_secs(1), "took {elapsed:?}");
}

// --- End to end with the app's real listener ---

struct App {
    _dir: ScratchDir,
    socket: PathBuf,
    listener: HookListener,
    events: EventSubscription<ActivityReported>,
}

fn app() -> App {
    let dir = ScratchDir::new();
    let socket = dir.0.join("tack-ide").join("hooks.sock");
    let bus: Arc<dyn EventBus<ActivityReported>> =
        Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let events = bus.subscribe();
    let listener = HookListener::start(
        socket.clone(),
        Arc::new(FixedClock::new(Timestamp::from_millis(0))),
        bus,
    )
    .expect("listener");
    App {
        _dir: dir,
        socket,
        listener,
        events,
    }
}

fn next_activity(events: &mut EventSubscription<ActivityReported>) -> ProviderActivity {
    next_event(events, TIMEOUT).expect("no activity").activity
}

fn awaited(activity: ProviderActivity) -> HookRequestId {
    let ProviderActivity::Claude(claude) = activity else {
        panic!("not a Claude activity");
    };
    let ClaudeHook::PermissionRequest(request) = claude.hook else {
        panic!("not a permission request");
    };
    request.awaiting.expect("the hook waits")
}

#[test]
fn the_apps_answer_reaches_claude() {
    let mut app = app();
    let hook = spawn_hook(&permission_request(), &app.socket, None);
    let request = awaited(next_activity(&mut app.events));

    app.listener
        .decisions()
        .send(
            &request,
            Some(&PermissionDecision::Deny {
                message: "Not on main".to_owned(),
                interrupt: false,
            }),
        )
        .expect("answered");
    let (output, _) = finish(hook);

    let printed: Value = serde_json::from_slice(&output.stdout).expect("JSON on stdout");
    assert_eq!(
        printed["hookSpecificOutput"]["decision"],
        json!({ "behavior": "deny", "message": "Not on main", "interrupt": false })
    );
    app.listener.stop();
}

#[test]
fn a_hook_killed_while_waiting_is_reported_closed() {
    let mut app = app();
    let mut hook = spawn_hook(&permission_request(), &app.socket, None);
    let request = awaited(next_activity(&mut app.events));

    // What Claude does when the user answers its prompt with Esc.
    hook.kill().expect("kill");
    hook.wait().expect("reaped");

    assert_eq!(
        next_activity(&mut app.events),
        ProviderActivity::HookRequestClosed {
            request,
            end: HookWaitEnd::Cut
        }
    );
    app.listener.stop();
}

#[test]
fn a_hook_whose_wait_runs_out_is_reported_so() {
    let mut app = app();
    let hook = spawn_hook(&permission_request(), &app.socket, Some(300));
    let request = awaited(next_activity(&mut app.events));

    assert_silent_success(&finish(hook).0);

    assert_eq!(
        next_activity(&mut app.events),
        ProviderActivity::HookRequestClosed {
            request,
            end: HookWaitEnd::RanOut
        }
    );
    app.listener.stop();
}

#[test]
fn stopping_the_app_releases_a_waiting_hook() {
    let mut app = app();
    let hook = spawn_hook(&permission_request(), &app.socket, None);
    awaited(next_activity(&mut app.events));

    app.listener.stop();
    let (output, elapsed) = finish(hook);

    assert_silent_success(&output);
    assert!(elapsed < Duration::from_secs(2), "took {elapsed:?}");
}
