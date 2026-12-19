use std::time::Duration;

use language::{
    LanguageError, LanguageServerId, LanguageServerLimits, SendToLanguageServerCommand,
};
use serde_json::{Value, json};

use crate::fakes::{ClientEvent, Fixture, MAIN_RS, ROOT, fixture, fixture_with, stop_calls};

const INITIALIZE: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
const INITIALIZED: &str = r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#;
const RESULT: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"capabilities":{"hoverProvider":true}}}"#;

fn send(fixture: &Fixture, id: LanguageServerId, message: &str) -> Result<(), LanguageError> {
    fixture
        .handlers
        .send_to_language_server
        .handle(SendToLanguageServerCommand {
            server_id: id.to_string(),
            message: message.to_owned(),
        })
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn forwards_the_editor_messages_to_the_server_unchanged_and_in_order() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);
    fixture.connect(id);

    send(&fixture, id, INITIALIZE).expect("sent");
    send(&fixture, id, INITIALIZED).expect("sent");

    assert_eq!(fixture.launcher.sent_to(id), vec![INITIALIZE, INITIALIZED]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_reconnecting_editor_gets_the_first_initialize_answer_without_reaching_the_server() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);
    fixture.connect(id);
    send(&fixture, id, INITIALIZE).expect("sent");
    fixture.launcher.server_says(0, RESULT);
    send(&fixture, id, INITIALIZED).expect("sent");

    // The webview reloaded: a new client connects and runs the handshake again.
    let client = fixture.connect(id);
    send(
        &fixture,
        id,
        r#"{"jsonrpc":"2.0","id":0,"method":"initialize"}"#,
    )
    .expect("sent");
    send(&fixture, id, INITIALIZED).expect("sent");

    assert_eq!(fixture.launcher.sent_to(id), vec![INITIALIZE, INITIALIZED]);
    let events = client.events();
    let [ClientEvent::Message(reply)] = events.as_slice() else {
        panic!("expected one reply, got {events:?}");
    };
    assert_eq!(
        serde_json::from_str::<Value>(reply).expect("json"),
        json!({ "jsonrpc": "2.0", "id": 0, "result": { "capabilities": { "hoverProvider": true } } })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn sending_counts_as_using_the_server() {
    let fixture = fixture_with(LanguageServerLimits::new(Duration::from_secs(30), 2));
    fixture.locator.install("rust-analyzer");
    let first = fixture.ready("/a", "rust", "/a/main.rs");
    fixture.clock.advance(Duration::from_secs(1));
    let second = fixture.ready("/b", "rust", "/b/main.rs");
    fixture.clock.advance(Duration::from_secs(1));
    send(&fixture, first, INITIALIZE).expect("sent");
    fixture.clock.advance(Duration::from_secs(1));

    let third = fixture.ready("/c", "rust", "/c/main.rs");

    let calls = fixture.launcher.calls();
    assert_eq!(calls[1..], stop_calls(second)[..]);
    assert_eq!(fixture.live(), vec![first, third]);
}

#[test]
fn rejects_an_unknown_server_or_a_malformed_id() {
    let fixture = fixture();
    let unknown = LanguageServerId::new();

    assert_eq!(
        send(&fixture, unknown, INITIALIZE),
        Err(LanguageError::NotRunning(unknown.to_string()))
    );
    assert_eq!(
        fixture
            .handlers
            .send_to_language_server
            .handle(SendToLanguageServerCommand {
                server_id: "nope".to_owned(),
                message: INITIALIZE.to_owned(),
            }),
        Err(LanguageError::InvalidId("nope".to_owned()))
    );
}
