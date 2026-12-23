//! The hook listener on either platform: frames in, activity out, who may connect, stopping.
//! What only a socket file has (its mode, a stale one, its folder) is in `hook_socket_files`;
//! what only a named pipe has, in `hook_pipe`.

use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use providers::wiring::{HookListener, HookListenerRules};
use providers::{ActivityReported, ClaudeHook, HookStamp, ProviderActivity};
use serde_json::json;
use shared::{BroadcastEventBus, EventBus, FixedClock, Timestamp};
use test_support::HookStream;

use crate::hook_support::{
    NOW, SESSION_ID, assert_no_more_events, envelope, fixture, frame, listening, listening_with,
    next_event, send, send_bytes,
};

pub fn start(socket: PathBuf) -> std::io::Result<HookListener> {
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
    assert!(matches!(claude.hook, ClaudeHook::Stop { .. }));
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

/// A user who is not the one running the tests.
fn someone_else() -> providers::wiring::HookUserId {
    #[cfg(unix)]
    return HookListenerRules::default().user + 1;
    #[cfg(windows)]
    return "S-1-5-21-1-2-3-1000".to_owned();
}

#[test]
fn the_listener_reads_the_user_running_it() {
    assert_ne!(HookListenerRules::default().user, someone_else());
    #[cfg(windows)]
    assert!(
        HookListenerRules::default().user.starts_with("S-1-5-"),
        "{}",
        HookListenerRules::default().user
    );
}

#[test]
fn a_connection_of_another_user_is_dropped_unread() {
    // The test cannot connect as someone else: the listener is told it belongs to someone else.
    let mut on = listening_with(HookListenerRules {
        user: someone_else(),
        ..HookListenerRules::default()
    });
    let mut stream = HookStream::connect(on.listener.socket_path()).expect("connect");

    // It may be closed before the frame is written.
    stream
        .write_all(&frame(envelope(fixture("stop")).to_string().as_bytes()))
        .ok();

    assert!(
        !matches!(stream.read_within(&mut [0_u8; 1], Duration::from_secs(1)), Ok(read) if read > 0),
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
    assert!(matches!(claude.hook, ClaudeHook::Stop { .. }));
    assert_no_more_events(&mut on.events);
}

#[test]
fn a_client_that_never_writes_does_not_stop_the_others() {
    let mut on = listening();
    let socket = on.listener.socket_path().to_path_buf();
    let _silent = HookStream::connect(&socket).expect("silent client");

    send(&socket, &envelope(fixture("stop")));

    next_event(&mut on.events);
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
    #[cfg(unix)]
    assert!(socket.exists(), "the first app's socket is untouched");
    HookStream::connect(&socket).expect("the first app still answers");
}

#[test]
fn stop_removes_the_socket_and_ends_the_listener() {
    let on = listening();
    let socket = on.listener.socket_path().to_path_buf();

    on.listener.stop();
    on.listener.stop();

    #[cfg(unix)]
    assert!(!socket.exists());
    assert!(HookStream::connect(&socket).is_err());
}

#[test]
fn dropping_the_listener_stops_it() {
    let on = listening();
    let socket = on.listener.socket_path().to_path_buf();

    drop(on.listener);

    #[cfg(unix)]
    assert!(!socket.exists());
    assert!(HookStream::connect(&socket).is_err());
}

#[test]
fn a_large_frame_is_read_whole() {
    let mut on = listening();
    let mut post = fixture("post_tool_use_in_subagent");
    post["tool_response"]["stdout"] = json!("x".repeat(1024 * 1024));

    let mut stream = HookStream::connect(on.listener.socket_path()).expect("connect");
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
fn the_listener_waits_for_slow_writers_up_to_a_limit() {
    let mut on = listening();
    let socket = on.listener.socket_path().to_path_buf();
    let body = envelope(fixture("stop")).to_string();
    let bytes = frame(body.as_bytes());

    let mut stream = HookStream::connect(&socket).expect("connect");
    stream.write_all(&bytes[..10]).expect("first half");
    std::thread::sleep(Duration::from_millis(100));
    stream.write_all(&bytes[10..]).expect("second half");
    drop(stream);

    next_event(&mut on.events);
}
