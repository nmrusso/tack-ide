//! Contract: the `notify` payload of `codex 0.169.0` (`agent-turn-complete`, the only type it
//! sends) decodes into a typed `CodexNotifyEvent`, routed to the app session like a Claude hook.
//! Unknown types are kept by name; unknown fields are ignored.

use std::path::PathBuf;

use providers::{CodexNotification, CodexNotifyEvent, ProviderActivity};
use serde_json::{Value, json};

use crate::hook_support::{
    SESSION_ID, assert_no_more_events, codex_fixture, listening, next_event, provider_envelope,
    send,
};

fn decode(payload: Value) -> CodexNotifyEvent {
    let mut on = listening();
    send(
        on.listener.socket_path(),
        &provider_envelope("codex", payload),
    );
    let event = next_event(&mut on.events);
    assert_eq!(event.session_id.to_string(), SESSION_ID);
    let ProviderActivity::Codex(codex) = event.activity else {
        panic!("not a Codex activity");
    };
    codex
}

#[test]
fn agent_turn_complete_carries_the_thread_turn_and_last_message() {
    let event = decode(codex_fixture("agent_turn_complete"));

    assert_eq!(
        event,
        CodexNotifyEvent {
            thread_id: Some("019b2c3d-4e5f-7a6b-8c9d-0e1f2a3b4c5d".to_owned()),
            turn_id: Some("019b2c3d-4e5f-7a6b-8c9d-0e1f2a3b4c5e".to_owned()),
            cwd: Some(PathBuf::from("/tmp/spike/repo")),
            notification: CodexNotification::AgentTurnComplete {
                last_assistant_message: Some(
                    "Rename complete and verified `cargo build` succeeds.".to_owned()
                ),
            },
        }
    );
}

#[test]
fn an_unknown_type_is_kept_by_name_and_mistyped_fields_are_missing() {
    let event = decode(json!({ "type": "approval-requested", "thread-id": 42, "extra": true }));

    assert_eq!(
        event,
        CodexNotifyEvent {
            thread_id: None,
            turn_id: None,
            cwd: None,
            notification: CodexNotification::Other {
                notification_type: "approval-requested".to_owned()
            },
        }
    );
}

#[test]
fn a_payload_without_a_type_or_not_an_object_is_dropped() {
    let mut on = listening();
    let socket = on.listener.socket_path().to_path_buf();

    send(
        &socket,
        &provider_envelope("codex", json!({ "thread-id": "t" })),
    );
    send(
        &socket,
        &provider_envelope("codex", json!("agent-turn-complete")),
    );
    send(
        &socket,
        &provider_envelope("codex", codex_fixture("agent_turn_complete")),
    );

    assert!(matches!(
        next_event(&mut on.events).activity,
        ProviderActivity::Codex(_)
    ));
    assert_no_more_events(&mut on.events);
}
