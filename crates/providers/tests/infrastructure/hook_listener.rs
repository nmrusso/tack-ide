use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixDatagram, UnixStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use providers::wiring::{HookListener, HookListenerRules, hook_socket_path};
use providers::{ActivityReported, ClaudeHook, HookStamp, ProviderActivity};
use serde_json::json;
use shared::{BroadcastEventBus, EventBus, FixedClock, Timestamp};

use crate::hook_support::{
    NOW, SESSION_ID, assert_no_more_events, envelope, fixture, frame, listening, listening_with,
    next_event, send, send_bytes, socket_dir, socket_path,
};

fn mode(path: &std::path::Path) -> u32 {
    fs::metadata(path).expect("metadata").permissions().mode() & 0o777
}

fn start(socket: PathBuf) -> std::io::Result<HookListener> {
    let bus: Arc<dyn EventBus<ActivityReported>> =
        Arc::new(BroadcastEventBus::<ActivityReported>::default());
    HookListener::start(socket, Arc::new(FixedClock::new(NOW)), bus)
}

#[test]
fn a_hook_frame_becomes_activity_of_its_session() {
    let mut on = listening();

    send(on.listener.socket_path(), &envelope(fixture("stop")));

    let event = next_event(&mut on.events);
    assert_eq!(event.session_id.to_string(), SESSION_ID);
    assert_eq!(event.at, NOW);
    assert_eq!(
        event.fired, None,
        "an envelope without a stamp is still read"
    );
    let ProviderActivity::Claude(claude) = event.activity else {
        panic!("not a Claude activity");
    };
    assert_eq!(claude.hook, ClaudeHook::Stop);
}

#[test]
fn the_time_its_hook_fired_is_read_and_a_malformed_one_is_ignored() {
    let mut on = listening();
    let socket = on.listener.socket_path().to_path_buf();
    let mut stamped = envelope(fixture("stop"));
    stamped["fired"] = json!({ "at_ms": 1_765_000_000_123_u64, "seq": 42 });
    let mut malformed = envelope(fixture("stop"));
    malformed["fired"] = json!("yesterday");

    send(&socket, &stamped);
    send(&socket, &malformed);

    assert_eq!(
        next_event(&mut on.events).fired,
        Some(HookStamp {
            fired_at: Timestamp::from_millis(1_765_000_000_123),
            seq: 42,
        })
    );
    assert_eq!(next_event(&mut on.events).fired, None, "the report is kept");
}

#[test]
fn frames_arrive_in_the_order_they_were_sent() {
    let mut on = listening();
    let socket = on.listener.socket_path().to_path_buf();

    for name in ["user_prompt_submit", "pre_tool_use_agent", "stop"] {
        send(&socket, &envelope(fixture(name)));
    }

    let names: Vec<String> = (0..3)
        .map(|_| {
            let ProviderActivity::Claude(claude) = next_event(&mut on.events).activity else {
                panic!("not a Claude activity");
            };
            claude.hook.event_name().to_owned()
        })
        .collect();
    assert_eq!(names, ["UserPromptSubmit", "PreToolUse", "Stop"]);
}

#[test]
fn the_socket_is_private_to_the_user() {
    let on = listening();
    let socket = on.listener.socket_path();

    assert!(
        fs::metadata(socket)
            .expect("socket")
            .file_type()
            .is_socket()
    );
    assert_eq!(mode(socket), 0o600);
    assert_eq!(mode(socket.parent().expect("dir")), 0o700);
}

#[test]
fn an_existing_directory_open_to_others_is_made_private() {
    let dir = socket_dir();
    let socket = socket_path(&dir);
    fs::DirBuilder::new()
        .mode(0o755)
        .create(socket.parent().expect("dir"))
        .expect("open dir");

    let _listener = start(socket.clone()).expect("listener");

    assert_eq!(mode(socket.parent().expect("dir")), 0o700);
}

#[test]
fn a_connection_of_another_user_is_dropped_unread() {
    // The test cannot connect as someone else: the listener is told it belongs to someone else.
    let mut on = listening_with(HookListenerRules {
        user: HookListenerRules::default().user + 1,
        ..HookListenerRules::default()
    });
    let mut stream = UnixStream::connect(on.listener.socket_path()).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .expect("timeout");

    // It may be closed before the frame is written.
    stream
        .write_all(&frame(envelope(fixture("stop")).to_string().as_bytes()))
        .ok();

    assert!(
        !matches!(stream.read(&mut [0_u8; 1]), Ok(read) if read > 0),
        "nothing is answered"
    );
    assert_no_more_events(&mut on.events);
}

#[test]
fn bad_frames_are_dropped_and_the_listener_keeps_serving() {
    let mut on = listening();
    let socket = on.listener.socket_path().to_path_buf();
    let stop = fixture("stop");

    // No session, a session that is not an id, another protocol version, another provider.
    let mut no_session = envelope(stop.clone());
    no_session["session_id"] = json!(null);
    send(&socket, &no_session);
    let mut bad_session = envelope(stop.clone());
    bad_session["session_id"] = json!("not-a-uuid");
    send(&socket, &bad_session);
    let mut future_version = envelope(stop.clone());
    future_version["v"] = json!(2);
    send(&socket, &future_version);
    let mut other_provider = envelope(stop.clone());
    other_provider["provider"] = json!("gemini");
    send(&socket, &other_provider);
    // A payload without `hook_event_name`, a body that is not JSON, a length over the limit,
    // a frame cut short, and a connection that sends nothing.
    send(&socket, &envelope(json!({ "session_id": "x" })));
    send_bytes(&socket, &frame(b"{not json"));
    send_bytes(&socket, &u32::MAX.to_be_bytes());
    send_bytes(&socket, &frame(b"{\"v\":1}")[..6]);
    send_bytes(&socket, b"");

    send(&socket, &envelope(stop));
    let event = next_event(&mut on.events);
    let ProviderActivity::Claude(claude) = event.activity else {
        panic!("not a Claude activity");
    };
    assert_eq!(claude.hook, ClaudeHook::Stop);
    assert_no_more_events(&mut on.events);
}

#[test]
fn a_client_that_never_writes_does_not_stop_the_others() {
    let mut on = listening();
    let socket = on.listener.socket_path().to_path_buf();
    let _silent = UnixStream::connect(&socket).expect("silent client");

    send(&socket, &envelope(fixture("stop")));

    next_event(&mut on.events);
}

#[test]
fn a_stale_socket_left_by_a_dead_app_is_replaced() {
    let dir = socket_dir();
    let socket = socket_path(&dir);
    fs::create_dir_all(socket.parent().expect("dir")).expect("dir");
    // A socket file nobody can connect to, as a dead app leaves it. Bound as a datagram socket
    // (never listening): a dropped stream listener could still accept for a moment while a
    // process another test forks holds a copy of its descriptor.
    drop(UnixDatagram::bind(&socket).expect("old socket"));
    assert!(socket.exists(), "the old socket file stays behind");
    assert!(
        UnixStream::connect(&socket).is_err(),
        "nobody answers on the old socket"
    );

    let listener = start(socket).expect("listener over a stale socket");

    UnixStream::connect(listener.socket_path()).expect("the new listener answers");
}

#[test]
fn a_live_socket_of_another_app_is_not_taken_over() {
    let first = listening();
    let socket = first.listener.socket_path().to_path_buf();

    let second = start(socket.clone());

    assert_eq!(
        second.err().map(|error| error.kind()),
        Some(ErrorKind::AddrInUse)
    );
    assert!(socket.exists(), "the first app's socket is untouched");
}

#[test]
fn a_file_that_is_not_a_socket_is_left_alone() {
    let dir = socket_dir();
    let socket = socket_path(&dir);
    fs::create_dir_all(socket.parent().expect("dir")).expect("dir");
    fs::write(&socket, "precious").expect("file");

    assert!(start(socket.clone()).is_err());
    assert_eq!(fs::read_to_string(&socket).expect("file"), "precious");
}

#[test]
fn a_directory_owned_by_someone_else_is_refused() {
    // `/` is owned by root: the listener must not put its socket in a directory it does not own.
    if nix_is_root() {
        return;
    }
    let result = start(PathBuf::from("/hooks.sock"));

    assert!(result.is_err());
}

fn nix_is_root() -> bool {
    fs::metadata("/proc/self").is_ok_and(|m| std::os::unix::fs::MetadataExt::uid(&m) == 0)
}

#[test]
fn stop_removes_the_socket_and_ends_the_listener() {
    let on = listening();
    let socket = on.listener.socket_path().to_path_buf();

    on.listener.stop();
    on.listener.stop();

    assert!(!socket.exists());
    assert!(UnixStream::connect(&socket).is_err());
}

#[test]
fn dropping_the_listener_stops_it() {
    let on = listening();
    let socket = on.listener.socket_path().to_path_buf();

    drop(on.listener);

    assert!(!socket.exists());
}

#[test]
fn a_large_frame_is_read_whole() {
    let mut on = listening();
    let mut post = fixture("post_tool_use_in_subagent");
    post["tool_response"]["stdout"] = json!("x".repeat(1024 * 1024));

    let mut stream = UnixStream::connect(on.listener.socket_path()).expect("connect");
    stream
        .write_all(&frame(envelope(post).to_string().as_bytes()))
        .expect("write");
    drop(stream);

    let ProviderActivity::Claude(claude) = next_event(&mut on.events).activity else {
        panic!("not a Claude activity");
    };
    assert_eq!(claude.hook.event_name(), "PostToolUse");
}

#[test]
fn the_default_socket_is_under_the_runtime_dir_with_a_private_tmp_fallback() {
    assert_eq!(
        hook_socket_path(Some("/run/user/1000".as_ref())),
        PathBuf::from("/run/user/1000/tack-ide/hooks.sock")
    );
    let uid = fs::metadata("/proc/self")
        .map(|m| std::os::unix::fs::MetadataExt::uid(&m))
        .expect("uid");
    let fallback = PathBuf::from(format!("/tmp/tack-ide-{uid}/hooks.sock"));
    assert_eq!(hook_socket_path(None), fallback);
    assert_eq!(hook_socket_path(Some("".as_ref())), fallback);
    assert_eq!(hook_socket_path(Some("relative".as_ref())), fallback);
}

#[test]
fn the_listener_waits_for_slow_writers_up_to_a_limit() {
    let mut on = listening();
    let socket = on.listener.socket_path().to_path_buf();
    let body = envelope(fixture("stop")).to_string();
    let bytes = frame(body.as_bytes());

    let mut stream = UnixStream::connect(&socket).expect("connect");
    stream.write_all(&bytes[..10]).expect("first half");
    std::thread::sleep(Duration::from_millis(100));
    stream.write_all(&bytes[10..]).expect("second half");
    drop(stream);

    next_event(&mut on.events);
}
