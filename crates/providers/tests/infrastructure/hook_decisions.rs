//! Request/response over the hook socket (TECHNICAL.md §3.5 Provider): a `PermissionRequest` frame
//! with a `request_id` keeps its connection open; the app answers it through `HookDecisions`
//! (one reply frame, then the connection closes), releases it without a decision, or reports it
//! closed when the hook goes away first.
//!
//! On Windows the app's end of a waiting hook's pipe closes once the hook closes its own (a pipe
//! read cannot be cut): `assert_closed` there only checks that nothing more comes, and the
//! listener's stop answers a waiting hook with no decision rather than closing on it.

use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

use providers::wiring::HookListenerRules;
use providers::{
    ClaudeHook, HookDecisionError, HookRequestId, HookWaitEnd, PermissionDecision, ProviderActivity,
};
use serde_json::{Value, json};
use test_support::HookStream;

use crate::hook_support::{
    SESSION_ID, assert_no_more_events, envelope, fixture, frame, listening, listening_with,
    next_event, send,
};

/// A hook that sent `envelope` and waits on its connection.
fn waiting_hook(socket: &Path, envelope: &Value) -> HookStream {
    let mut stream = HookStream::connect(socket).expect("connect");
    stream
        .write_all(&frame(envelope.to_string().as_bytes()))
        .expect("write");
    stream
}

fn request_envelope(request_id: &str) -> Value {
    let mut envelope = envelope(fixture("permission_request"));
    envelope["request_id"] = json!(request_id);
    envelope
}

fn id(text: &str) -> HookRequestId {
    HookRequestId::parse(text).expect("valid id")
}

/// How long a read may block.
const READ_WAIT: Duration = Duration::from_secs(3);
/// How long nothing must come on Windows, where the app's end stays open (see the module doc).
const SILENCE: Duration = Duration::from_millis(300);

/// The reply frame the app wrote, then the end of the connection.
fn read_reply(stream: &mut HookStream) -> Value {
    let body = reply_body(stream);
    assert_closed(stream);
    serde_json::from_slice(&body).expect("JSON reply")
}

fn reply_body(stream: &mut HookStream) -> Vec<u8> {
    let mut length = [0_u8; 4];
    stream
        .read_exact_within(&mut length, READ_WAIT)
        .expect("reply length");
    let mut body = vec![0_u8; u32::from_be_bytes(length) as usize];
    stream
        .read_exact_within(&mut body, READ_WAIT)
        .expect("reply body");
    body
}

fn assert_closed(stream: &mut HookStream) {
    match stream.read_to_end_within(if cfg!(windows) { SILENCE } else { READ_WAIT }) {
        Ok(rest) => assert!(rest.is_empty(), "nothing after the reply: {rest:?}"),
        Err(error) if cfg!(windows) && error.kind() == ErrorKind::TimedOut => {}
        Err(error) => assert_eq!(error.kind(), ErrorKind::ConnectionReset),
    }
}

/// The send found no hook waiting on `request`.
fn assert_gone(sent: Result<(), HookDecisionError>, request: &str) {
    assert!(
        matches!(&sent, Err(HookDecisionError::Gone(gone)) if *gone == id(request)),
        "{sent:?}"
    );
}

fn awaiting_of(activity: &ProviderActivity) -> Option<HookRequestId> {
    match activity {
        ProviderActivity::Claude(event) => match &event.hook {
            ClaudeHook::PermissionRequest(request) => request.awaiting.clone(),
            other => panic!("not a permission request: {other:?}"),
        },
        other => panic!("not a Claude activity: {other:?}"),
    }
}

#[test]
fn a_request_waits_on_its_connection_for_the_apps_decision() {
    let mut on = listening();
    let mut hook = waiting_hook(on.listener.socket_path(), &request_envelope("r-1"));
    let event = next_event(&mut on.events);
    assert_eq!(awaiting_of(&event.activity), Some(id("r-1")));
    let suggestion = fixture("permission_request")["permission_suggestions"][0].clone();

    on.listener
        .decisions()
        .send(
            &id("r-1"),
            Some(&PermissionDecision::Allow {
                updated_input: None,
                updated_permissions: vec![suggestion.clone()],
            }),
        )
        .expect("answered");

    assert_eq!(
        read_reply(&mut hook),
        json!({
            "v": 1,
            "request_id": "r-1",
            "decision": { "behavior": "allow", "updatedPermissions": [suggestion] }
        })
    );
    assert_no_more_events(&mut on.events);
}

#[test]
fn a_request_is_answered_once() {
    let mut on = listening();
    let mut hook = waiting_hook(on.listener.socket_path(), &request_envelope("r-1"));
    next_event(&mut on.events);
    let deny = PermissionDecision::Deny {
        message: "not now".to_owned(),
        interrupt: false,
    };

    on.listener
        .decisions()
        .send(&id("r-1"), Some(&deny))
        .expect("answered");

    assert_eq!(
        read_reply(&mut hook)["decision"],
        json!({ "behavior": "deny", "message": "not now", "interrupt": false })
    );
    assert_gone(on.listener.decisions().send(&id("r-1"), Some(&deny)), "r-1");
}

#[test]
fn an_updated_input_goes_with_the_allow() {
    let mut on = listening();
    let mut hook = waiting_hook(on.listener.socket_path(), &request_envelope("r-1"));
    next_event(&mut on.events);
    let answered = json!({ "questions": [], "answers": { "Color?": "Blue" } });

    on.listener
        .decisions()
        .send(
            &id("r-1"),
            Some(&PermissionDecision::Allow {
                updated_input: Some(answered.clone()),
                updated_permissions: Vec::new(),
            }),
        )
        .expect("answered");

    assert_eq!(
        read_reply(&mut hook)["decision"],
        json!({ "behavior": "allow", "updatedInput": answered })
    );
}

#[test]
fn a_released_request_gets_no_decision() {
    let mut on = listening();
    let mut hook = waiting_hook(on.listener.socket_path(), &request_envelope("r-1"));
    next_event(&mut on.events);

    on.listener
        .decisions()
        .send(&id("r-1"), None)
        .expect("released");

    assert_eq!(
        read_reply(&mut hook),
        json!({ "v": 1, "request_id": "r-1", "decision": null })
    );
    assert_no_more_events(&mut on.events);
}

#[test]
fn a_request_whose_hook_ends_first_is_reported_closed() {
    let mut on = listening();
    let hook = waiting_hook(on.listener.socket_path(), &request_envelope("r-1"));
    next_event(&mut on.events);

    drop(hook);

    let closed = next_event(&mut on.events);
    assert_eq!(closed.session_id.to_string(), SESSION_ID);
    assert_eq!(closed.fired, None);
    assert_eq!(
        closed.activity,
        ProviderActivity::HookRequestClosed {
            request: id("r-1"),
            end: HookWaitEnd::Cut
        }
    );
    assert_gone(on.listener.decisions().send(&id("r-1"), None), "r-1");
}

#[test]
fn only_a_hook_that_says_so_ended_because_its_wait_ran_out() {
    let last_words = |frame: &[u8]| {
        let mut on = listening();
        let mut hook = waiting_hook(on.listener.socket_path(), &request_envelope("r-1"));
        next_event(&mut on.events);
        hook.write_all(frame).expect("last words");
        drop(hook);
        match next_event(&mut on.events).activity {
            ProviderActivity::HookRequestClosed { request, end } => {
                assert_eq!(request, id("r-1"));
                end
            }
            other => panic!("not the hook's end: {other:?}"),
        }
    };
    let say = |words: Value| frame(words.to_string().as_bytes());
    let over = json!({ "v": 1, "request_id": "r-1", "wait_over": true });

    assert_eq!(last_words(&say(over.clone())), HookWaitEnd::RanOut);
    let mut cut_short = say(over);
    cut_short.truncate(20);
    for ignored in [
        cut_short,
        say(json!({ "v": 1, "request_id": "r-2", "wait_over": true })),
        say(json!({ "v": 1, "request_id": "r-1", "wait_over": false })),
        say(json!({ "v": 2, "request_id": "r-1", "wait_over": true })),
        b"not a frame".to_vec(),
        vec![b'x'; 100_000],
    ] {
        assert_eq!(
            last_words(&ignored),
            HookWaitEnd::Cut,
            "{:?}",
            &ignored[..11]
        );
    }
}

// Linux only: a read shutdown fails the peer's writes on Linux only (and needs a socket).
#[cfg(target_os = "linux")]
#[test]
fn a_reply_that_cannot_be_written_keeps_the_io_error_as_its_cause() {
    use std::error::Error;
    use std::io::{self, Write};

    let mut on = listening();
    let socket = on.listener.socket_path().to_path_buf();
    let hook = std::os::unix::net::UnixStream::connect(&socket).expect("connect");
    Write::write_all(
        &mut &hook,
        &frame(request_envelope("r-1").to_string().as_bytes()),
    )
    .expect("write");
    next_event(&mut on.events);
    // The hook still waits (its connection is open) but reads nothing any more.
    hook.shutdown(std::net::Shutdown::Read).expect("shutdown");

    let sent = on.listener.decisions().send(&id("r-1"), None);

    let Err(error) = sent else {
        panic!("the reply was written");
    };
    assert!(
        matches!(&error, HookDecisionError::Undelivered { request, .. } if *request == id("r-1")),
        "{error:?}"
    );
    let cause = error
        .source()
        .and_then(|cause| cause.downcast_ref::<io::Error>())
        .map(io::Error::kind);
    assert_eq!(cause, Some(ErrorKind::BrokenPipe));
    let cause = error.source().map(ToString::to_string).expect("a cause");
    assert!(!error.to_string().contains(&cause), "{error}");
    let rendered = shared::error_chain(&error);
    assert_eq!(rendered.matches(&cause).count(), 1, "{rendered}");
    assert_gone(on.listener.decisions().send(&id("r-1"), None), "r-1");
}

#[test]
fn waiting_requests_do_not_hold_other_hooks() {
    let mut on = listening();
    let socket = on.listener.socket_path().to_path_buf();
    let mut first = waiting_hook(&socket, &request_envelope("r-1"));
    let mut second = waiting_hook(&socket, &request_envelope("r-2"));
    send(&socket, &envelope(fixture("stop")));

    assert_eq!(
        awaiting_of(&next_event(&mut on.events).activity),
        Some(id("r-1"))
    );
    assert_eq!(
        awaiting_of(&next_event(&mut on.events).activity),
        Some(id("r-2"))
    );
    let ProviderActivity::Claude(stop) = next_event(&mut on.events).activity else {
        panic!("not Claude");
    };
    assert!(matches!(stop.hook, ClaudeHook::Stop { .. }));

    on.listener
        .decisions()
        .send(&id("r-2"), None)
        .expect("second");
    on.listener
        .decisions()
        .send(&id("r-1"), None)
        .expect("first");
    assert_eq!(read_reply(&mut second)["request_id"], "r-2");
    assert_eq!(read_reply(&mut first)["request_id"], "r-1");
}

#[test]
fn stopping_the_listener_releases_the_waiting_hooks() {
    let mut on = listening();
    let mut hook = waiting_hook(on.listener.socket_path(), &request_envelope("r-1"));
    next_event(&mut on.events);

    on.listener.stop();

    if cfg!(windows) {
        assert_eq!(
            serde_json::from_slice::<Value>(&reply_body(&mut hook)).expect("JSON reply"),
            json!({ "v": 1, "request_id": "r-1", "decision": null })
        );
    }
    assert_closed(&mut hook);
}

#[test]
fn only_a_permission_request_with_a_valid_id_waits() {
    let mut on = listening();
    let socket = on.listener.socket_path().to_path_buf();
    let mut stop = envelope(fixture("stop"));
    stop["request_id"] = json!("r-1");
    let mut stop_hook = waiting_hook(&socket, &stop);
    let mut odd_hook = waiting_hook(&socket, &request_envelope("not/valid"));

    let ProviderActivity::Claude(event) = next_event(&mut on.events).activity else {
        panic!("not Claude");
    };
    assert!(matches!(event.hook, ClaudeHook::Stop { .. }));
    assert_eq!(awaiting_of(&next_event(&mut on.events).activity), None);
    assert_closed(&mut stop_hook);
    assert_closed(&mut odd_hook);
    assert_gone(on.listener.decisions().send(&id("r-1"), None), "r-1");
}

const OTHER_SESSION_ID: &str = "0190bbbb-0000-7000-8000-000000000002";

#[test]
fn a_frame_repeating_a_waiting_id_never_touches_the_original_request() {
    for session in [SESSION_ID, OTHER_SESSION_ID] {
        let mut on = listening();
        let socket = on.listener.socket_path().to_path_buf();
        let mut original = waiting_hook(&socket, &request_envelope("r-1"));
        next_event(&mut on.events);
        let mut repeated = request_envelope("r-1");
        repeated["session_id"] = json!(session);

        let mut impostor = waiting_hook(&socket, &repeated);

        // It is reported (that session asks something), but nobody can answer it from the app.
        let event = next_event(&mut on.events);
        assert_eq!(event.session_id.to_string(), session);
        assert_eq!(awaiting_of(&event.activity), None);
        assert_closed(&mut impostor);
        // Its end says nothing of the original, which is still answered.
        assert_no_more_events(&mut on.events);
        on.listener
            .decisions()
            .send(&id("r-1"), None)
            .expect("the original still waits");
        assert_eq!(read_reply(&mut original)["request_id"], "r-1");
    }
}

#[test]
fn over_the_limit_of_waiting_hooks_the_terminal_answers() {
    let mut on = listening_with(HookListenerRules {
        max_waiting: 2,
        ..HookListenerRules::default()
    });
    let socket = on.listener.socket_path().to_path_buf();
    let mut first = waiting_hook(&socket, &request_envelope("r-1"));
    let _second = waiting_hook(&socket, &request_envelope("r-2"));
    let mut third = waiting_hook(&socket, &request_envelope("r-3"));

    let awaited: Vec<Option<HookRequestId>> = (0..3)
        .map(|_| awaiting_of(&next_event(&mut on.events).activity))
        .collect();
    assert_eq!(awaited, [Some(id("r-1")), Some(id("r-2")), None]);
    assert_closed(&mut third);

    // One answered makes room for the next.
    on.listener
        .decisions()
        .send(&id("r-1"), None)
        .expect("answered");
    read_reply(&mut first);
    let _fourth = waiting_hook(&socket, &request_envelope("r-4"));
    assert_eq!(
        awaiting_of(&next_event(&mut on.events).activity),
        Some(id("r-4"))
    );
}
