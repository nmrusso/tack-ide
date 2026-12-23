//! `tack-hook`: what every Claude hook and Codex `notify` of an app session runs (TECHNICAL.md
//! §3.5 Provider, Status). Reads the payload (JSON) and sends it to the app as one frame on its
//! Unix socket (a named pipe on Windows), tagged with the session's `TACK_SESSION_ID`:
//!
//! - `tack-hook claude` (the default): the hook payload on stdin.
//! - `tack-hook codex <json>`: Codex appends the notification's JSON as the last argument and
//!   writes nothing to stdin, so stdin is not read.
//!
//! Wire protocol (one frame per connection; the app side is `providers`' `hook_frame_reader` and
//! `hook_envelope_mapper`):
//!
//! ```text
//! u32 big-endian length N | N bytes of JSON:
//! {"v": 1, "provider": "claude", "session_id": "<TACK_SESSION_ID>",
//!  "fired": {"at_ms": <wall-clock ms>, "seq": <ns within that ms>}, "payload": {…}}
//! ```
//!
//! `fired` is read from the clock as the hook starts (before stdin), so the app orders a
//! session's reports by when its hooks fired, not by when their frames arrived (hooks run as
//! separate processes and can connect out of order). `seq` breaks ties within a millisecond.
//! The app reads it tolerantly: a frame without it (an older hook) is ordered by arrival.
//!
//! It must never get in Claude's way:
//! - Everything (stdin, connect, write) runs under one `BUDGET` (`TACK_HOOK_BUDGET_MS`
//!   overrides it, kept between 100 ms and 10 s); when it runs out the process just exits.
//! - It always exits 0 and prints nothing (Claude reads a hook's stdout as context or as a
//!   decision, and shows non-zero exits to the user), except the app's decision on a
//!   permission request (below).
//! - No session id, a payload that is not JSON (or none), no app listening: nothing is sent.
//!
//! Permission requests (a Claude `PermissionRequest` hook, TECHNICAL.md §3.5 Provider): the frame
//! also carries `"request_id": "<32 random hex digits>"` (nobody can guess one that waits) and the
//! connection stays open (the app watches it: the hook going away means Claude killed it). Without
//! randomness the frame goes without an id and the hook does not wait. The app answers with one frame on the
//! same connection, `{"v": 1, "request_id": "<id>", "decision": {…} | null}`; a decision for
//! this request is printed as `{"hookSpecificOutput": {"hookEventName": "PermissionRequest",
//! "decision": {…}}}`. Claude shows its own prompt meanwhile and takes whichever answer comes
//! first, except for a background subagent, whose prompt shows only once this hook ended: until then
//! the app is where the user answers. The hook waits up to `DECISION_WAIT` (1 h;
//! `TACK_HOOK_DECISION_WAIT_MS` overrides it), and with no decision (none sent, the app gone
//! or never there, a reply for another request) it exits 0 silently — the prompt answers. When its
//! wait ran out it says so first, with one more frame: `{"v": 1, "request_id": "<id>",
//! "wait_over": true}`; a killed hook cannot, so the app knows that Claude asks in its terminal now.
//!
//! Socket: `$TACK_HOOK_SOCKET` (the app sets it on the session), else
//! `$XDG_RUNTIME_DIR/tack-ide/hooks.sock`, else `/tmp/tack-ide-<uid>/hooks.sock`
//! (same default as `providers`' `hook_socket_path`). Windows: the app's named pipe
//! (`\\.\pipe\tack-ide-hooks-<random>`), whose name only `$TACK_HOOK_SOCKET` gives; without it
//! nothing is sent.

use std::env;
use std::ffi::OsString;
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

/// Everything must be done within this, or the hook gives up.
const BUDGET: Duration = Duration::from_millis(1500);
/// Overrides `BUDGET`, in milliseconds (tests on a loaded machine), within `MIN_BUDGET` and
/// `MAX_BUDGET`.
const BUDGET_ENV: &str = "TACK_HOOK_BUDGET_MS";
/// Less would give up on every report before it is sent.
const MIN_BUDGET: Duration = Duration::from_millis(100);
/// More would hold Claude up on every hook.
const MAX_BUDGET: Duration = Duration::from_secs(10);
/// Same limit as the app's listener.
const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;
const PROTOCOL_VERSION: u64 = 1;
/// How long a permission request waits for the app's decision (Claude's own prompt is on screen
/// meanwhile; its timeout for this hook is a little longer).
const DECISION_WAIT: Duration = Duration::from_secs(3600);
/// Overrides `DECISION_WAIT`, in milliseconds (tests).
const DECISION_WAIT_ENV: &str = "TACK_HOOK_DECISION_WAIT_MS";
/// How much longer than the wait `main` gives the worker to say it ran out.
const FAREWELL_BUDGET: Duration = Duration::from_millis(500);
/// The hook whose run waits for the app's decision.
const DECISION_EVENT: &str = "PermissionRequest";

/// What the worker tells `main`.
enum Progress {
    /// The request was sent and waits for the app's decision.
    Waiting,
    /// The app decided: what to print for Claude.
    Decided(String),
}

fn main() {
    let fired = fired_now();
    let mut args = env::args_os().skip(1);
    let provider = args
        .next()
        .and_then(|arg| arg.into_string().ok())
        .unwrap_or_else(|| "claude".to_owned());
    let last_arg = args.last();
    let budget = budget(non_empty_var(BUDGET_ENV));
    let (progress, updates) = mpsc::channel();
    // The worker drops `progress` when it is done: `recv_timeout` then returns at once.
    thread::spawn(move || forward(&provider, last_arg, fired, budget, &progress));
    // Returning from `main` ends the process, even with the worker still blocked.
    if matches!(updates.recv_timeout(budget), Ok(Progress::Waiting))
        && let Ok(Progress::Decided(output)) =
            updates.recv_timeout(decision_wait().saturating_add(FAREWELL_BUDGET))
    {
        let mut stdout = io::stdout().lock();
        stdout.write_all(output.as_bytes()).ok();
        stdout.flush().ok();
    }
}

/// The budget `value` (`BUDGET_ENV`) asks for, kept within its bounds; `BUDGET` without one.
fn budget(value: Option<OsString>) -> Duration {
    millis_or(value, BUDGET).clamp(MIN_BUDGET, MAX_BUDGET)
}

fn decision_wait() -> Duration {
    millis_or(non_empty_var(DECISION_WAIT_ENV), DECISION_WAIT)
}

/// `value`, a number of milliseconds, as a duration; `default` without one.
fn millis_or(value: Option<OsString>, default: Duration) -> Duration {
    value
        .and_then(|millis| millis.into_string().ok())
        .and_then(|millis| millis.parse().ok())
        .map_or(default, Duration::from_millis)
}

/// When the hook fired: `(wall-clock ms, ns within that ms)`; `None` before 1970.
fn fired_now() -> Option<(u64, u32)> {
    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    let ms = u64::try_from(since_epoch.as_millis()).ok()?;
    Some((ms, since_epoch.subsec_nanos() % 1_000_000))
}

fn forward(
    provider: &str,
    last_arg: Option<OsString>,
    fired: Option<(u64, u32)>,
    budget: Duration,
    progress: &Sender<Progress>,
) -> Option<()> {
    let session_id = non_empty_var("TACK_SESSION_ID")?.into_string().ok()?;
    let input = if provider == "codex" {
        last_arg?.into_string().ok()?.into_bytes()
    } else {
        let mut input = Vec::new();
        io::stdin()
            .take(u64::try_from(MAX_FRAME_BYTES * 4).unwrap_or(u64::MAX))
            .read_to_end(&mut input)
            .ok()?;
        input
    };
    let payload: Value = serde_json::from_slice(&input).ok()?;
    let request_id = (provider == "claude"
        && payload.get("hook_event_name").and_then(Value::as_str) == Some(DECISION_EVENT))
    .then(random_request_id)
    .flatten();
    let body = envelope(provider, &session_id, fired, request_id.as_deref(), payload)?;
    let stream = HookStream::connect(&socket_path()?, budget).ok()?;
    write_frame(&stream, &body).ok()?;
    let Some(request_id) = request_id else {
        return stream.finish().ok();
    };
    // The write side stays open: the app reads its closing as the hook going away.
    progress.send(Progress::Waiting).ok()?;
    let reply = match stream.read_reply(decision_wait()) {
        Ok(reply) => reply,
        // The read timed out: the app is there and did not answer.
        Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
            let farewell = json!({
                "v": PROTOCOL_VERSION,
                "request_id": request_id,
                "wait_over": true,
            });
            return write_frame(&stream, farewell.to_string().as_bytes()).ok();
        }
        Err(_) => return None,
    };
    let output = decision_output(&reply, &request_id)?;
    progress.send(Progress::Decided(output)).ok()
}

/// Names this run's request: 128 random bits from the system, in hex; `None` when it gives none.
fn random_request_id() -> Option<String> {
    let mut random = [0_u8; 16];
    getrandom::fill(&mut random).ok()?;
    Some(format!("{:032x}", u128::from_ne_bytes(random)))
}

/// Sends one frame: `u32` big-endian length, then the body.
fn write_frame(stream: &HookStream, body: &[u8]) -> io::Result<()> {
    let length = u32::try_from(body.len()).map_err(|_| ErrorKind::InvalidInput)?;
    let mut frame = Vec::with_capacity(body.len() + 4);
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(body);
    stream.write_all(&frame)?;
    stream.flush()
}

/// One frame from the app.
fn read_frame(stream: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut length = [0_u8; 4];
    stream.read_exact(&mut length)?;
    let length = usize::try_from(u32::from_be_bytes(length)).unwrap_or(usize::MAX);
    if length == 0 || length > MAX_FRAME_BYTES {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut body = vec![0_u8; length];
    stream.read_exact(&mut body)?;
    Ok(body)
}

/// What to print for Claude when `reply` decides `request_id`; `None` for no decision, a reply
/// to another request, of another version or malformed.
fn decision_output(reply: &[u8], request_id: &str) -> Option<String> {
    let reply: Value = serde_json::from_slice(reply).ok()?;
    if reply.get("v").and_then(Value::as_u64) != Some(PROTOCOL_VERSION)
        || reply.get("request_id").and_then(Value::as_str) != Some(request_id)
    {
        return None;
    }
    let decision = reply.get("decision")?;
    let behavior = decision.get("behavior").and_then(Value::as_str)?;
    if !matches!(behavior, "allow" | "deny") {
        return None;
    }
    let output = json!({
        "hookSpecificOutput": { "hookEventName": DECISION_EVENT, "decision": decision }
    });
    serde_json::to_string(&output).ok()
}

/// The envelope's bytes; a payload too big loses its `tool_response` (a tool's output; the
/// app only reads an `Agent` call's, and does without it), and is dropped if still too big.
fn envelope(
    provider: &str,
    session_id: &str,
    fired: Option<(u64, u32)>,
    request_id: Option<&str>,
    mut payload: Value,
) -> Option<Vec<u8>> {
    let wrap = |payload: &Value| {
        let mut envelope = json!({
            "v": PROTOCOL_VERSION,
            "provider": provider,
            "session_id": session_id,
            "payload": payload,
        });
        if let (Some((at_ms, seq)), Some(fields)) = (fired, envelope.as_object_mut()) {
            fields.insert("fired".to_owned(), json!({ "at_ms": at_ms, "seq": seq }));
        }
        if let (Some(request_id), Some(fields)) = (request_id, envelope.as_object_mut()) {
            fields.insert("request_id".to_owned(), json!(request_id));
        }
        serde_json::to_vec(&envelope).ok()
    };
    let body = wrap(&payload)?;
    if body.len() <= MAX_FRAME_BYTES {
        return Some(body);
    }
    payload.as_object_mut()?.remove("tool_response")?;
    wrap(&payload).filter(|body| body.len() <= MAX_FRAME_BYTES)
}

#[cfg(unix)]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the same signature as on Windows, where the pipe has no default"
)]
fn socket_path() -> Option<PathBuf> {
    Some(non_empty_var("TACK_HOOK_SOCKET").map_or_else(
        || default_socket_path(env::var_os("XDG_RUNTIME_DIR").as_deref()),
        PathBuf::from,
    ))
}

/// The app's pipe, which has no default name (the app picks a new one each start).
#[cfg(windows)]
fn socket_path() -> Option<PathBuf> {
    non_empty_var("TACK_HOOK_SOCKET").map(PathBuf::from)
}

#[cfg(unix)]
fn default_socket_path(xdg_runtime_dir: Option<&std::ffi::OsStr>) -> PathBuf {
    match xdg_runtime_dir
        .map(Path::new)
        .filter(|dir| dir.is_absolute())
    {
        Some(runtime) => runtime.join("tack-ide").join("hooks.sock"),
        None => PathBuf::from("/tmp")
            .join(format!("tack-ide-{}", nix::unistd::getuid()))
            .join("hooks.sock"),
    }
}

/// The connection to the app: a Unix socket.
#[cfg(unix)]
struct HookStream(std::os::unix::net::UnixStream);

#[cfg(unix)]
impl HookStream {
    /// Connects to `path`; writes give up after `budget`.
    fn connect(path: &Path, budget: Duration) -> io::Result<Self> {
        let stream = std::os::unix::net::UnixStream::connect(path)?;
        stream.set_write_timeout(Some(budget))?;
        Ok(Self(stream))
    }

    /// The app's reply, waited for up to `wait` (`WouldBlock` or `TimedOut` past it).
    fn read_reply(&self, wait: Duration) -> io::Result<Vec<u8>> {
        self.0.set_read_timeout(Some(wait))?;
        read_frame(&mut &self.0)
    }

    /// Ends the connection after the frame: the app reads its end.
    fn finish(self) -> io::Result<()> {
        self.0.shutdown(std::net::Shutdown::Write)
    }

    fn write_all(&self, bytes: &[u8]) -> io::Result<()> {
        (&self.0).write_all(bytes)
    }

    fn flush(&self) -> io::Result<()> {
        (&self.0).flush()
    }
}

/// The connection to the app: its named pipe. `main` bounds the whole run (`budget`), so a
/// write needs no bound of its own; a read cannot have one, so the reply is read on a thread
/// of its own and waited for.
#[cfg(windows)]
struct HookStream(
    std::sync::Arc<
        interprocess::os::windows::named_pipe::DuplexPipeStream<
            interprocess::os::windows::named_pipe::pipe_mode::Bytes,
        >,
    >,
);

#[cfg(windows)]
impl HookStream {
    fn connect(path: &Path, budget: Duration) -> io::Result<Self> {
        use interprocess::ConnectWaitMode;
        use interprocess::os::windows::named_pipe::{DuplexPipeStream, pipe_mode};

        DuplexPipeStream::<pipe_mode::Bytes>::connect_by_path_with_wait_mode(
            path,
            ConnectWaitMode::Timeout(budget),
        )
        .map(|pipe| Self(std::sync::Arc::new(pipe)))
    }

    fn read_reply(&self, wait: Duration) -> io::Result<Vec<u8>> {
        let (reply, replied) = mpsc::sync_channel(1);
        let pipe = self.0.clone();
        thread::spawn(move || {
            reply.send(read_frame(&mut &*pipe)).ok();
        });
        replied
            .recv_timeout(wait)
            .unwrap_or_else(|error| match error {
                mpsc::RecvTimeoutError::Timeout => Err(ErrorKind::TimedOut.into()),
                mpsc::RecvTimeoutError::Disconnected => Err(ErrorKind::BrokenPipe.into()),
            })
    }

    /// Ends the connection after the frame (`write_frame` waited until the app read it).
    #[expect(
        clippy::unnecessary_wraps,
        reason = "the same signature as on Unix, where ending the socket can fail"
    )]
    fn finish(self) -> io::Result<()> {
        drop(self);
        Ok(())
    }

    fn write_all(&self, bytes: &[u8]) -> io::Result<()> {
        Write::write_all(&mut &*self.0, bytes)
    }

    /// Waits until the app read what was written (the pipe drops nothing when closed then).
    fn flush(&self) -> io::Result<()> {
        Write::flush(&mut &*self.0)
    }
}

fn non_empty_var(name: &str) -> Option<OsString> {
    env::var_os(name).filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Unix only: Windows has no default (the app's pipe has a name of its own each start).
    #[test]
    #[cfg(unix)]
    fn the_default_socket_is_under_the_runtime_dir_with_a_tmp_fallback() {
        assert_eq!(
            default_socket_path(Some("/run/user/1000".as_ref())),
            PathBuf::from("/run/user/1000/tack-ide/hooks.sock")
        );
        let fallback = PathBuf::from(format!(
            "/tmp/tack-ide-{}/hooks.sock",
            nix::unistd::getuid()
        ));
        assert_eq!(default_socket_path(None), fallback);
        assert_eq!(default_socket_path(Some("relative".as_ref())), fallback);
    }

    #[test]
    fn a_payload_too_big_even_without_tool_output_is_dropped() {
        let payload = json!({ "hook_event_name": "Stop", "x": "y".repeat(MAX_FRAME_BYTES) });

        assert_eq!(envelope("claude", "s", Some((1, 0)), None, payload), None);
    }

    #[test]
    fn only_a_decision_for_this_request_is_printed() {
        let reply = |request_id: &str, decision: Value| {
            json!({ "v": 1, "request_id": request_id, "decision": decision })
                .to_string()
                .into_bytes()
        };
        let allow = json!({ "behavior": "allow" });

        assert_eq!(
            decision_output(&reply("r", allow.clone()), "r")
                .map(|out| serde_json::from_str::<Value>(&out).ok()),
            Some(Some(json!({
                "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": allow }
            })))
        );
        assert_eq!(decision_output(&reply("other", allow), "r"), None);
        assert_eq!(decision_output(&reply("r", Value::Null), "r"), None);
        assert_eq!(
            decision_output(&reply("r", json!({ "behavior": "ask" })), "r"),
            None
        );
        assert_eq!(decision_output(b"not json", "r"), None);
    }

    #[test]
    fn a_wait_in_milliseconds_overrides_its_default_only_when_it_is_a_number() {
        let default = Duration::from_secs(7);

        assert_eq!(
            millis_or(Some(OsString::from("2500")), default),
            Duration::from_millis(2500)
        );
        assert_eq!(millis_or(None, default), default);
        assert_eq!(millis_or(Some(OsString::from("soon")), default), default);
        assert_eq!(millis_or(Some(OsString::from("-1")), default), default);
    }

    #[test]
    fn the_budget_override_stays_within_its_bounds() {
        assert_eq!(budget(None), BUDGET);
        assert_eq!(budget(Some(OsString::from("soon"))), BUDGET);
        assert_eq!(
            budget(Some(OsString::from("2500"))),
            Duration::from_millis(2500)
        );
        // No time at all would drop every report; hours would block Claude.
        assert_eq!(budget(Some(OsString::from("0"))), MIN_BUDGET);
        assert_eq!(budget(Some(OsString::from("86400000"))), MAX_BUDGET);
    }

    #[test]
    fn the_wire_constants_are_the_apps_listeners() {
        assert_eq!(MAX_FRAME_BYTES, providers::wiring::HOOK_MAX_FRAME_BYTES);
        assert_eq!(PROTOCOL_VERSION, providers::wiring::HOOK_PROTOCOL_VERSION);
        assert_eq!(
            DECISION_WAIT,
            providers::ClaudePermissionRequest::DECISION_WAIT
        );
        #[cfg(unix)]
        for xdg_runtime_dir in [Some("/run/user/1000"), Some("relative"), None] {
            let xdg_runtime_dir = xdg_runtime_dir.map(std::ffi::OsStr::new);
            assert_eq!(
                default_socket_path(xdg_runtime_dir),
                providers::wiring::hook_socket_path(xdg_runtime_dir)
            );
        }
    }

    #[test]
    fn a_request_id_is_random_and_one_the_app_takes() {
        let ids: Vec<String> = (0..2).filter_map(|_| random_request_id()).collect();

        assert_eq!(ids.len(), 2);
        assert_ne!(ids[0], ids[1]);
        for id in &ids {
            assert_eq!(id.len(), 32, "{id}");
            assert!(id.bytes().all(|byte| byte.is_ascii_hexdigit()), "{id}");
            assert!(providers::HookRequestId::parse(id).is_some(), "{id}");
        }
    }
}
