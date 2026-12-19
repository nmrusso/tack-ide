use std::sync::Arc;

use language::wiring::{LanguageConfig, LanguageHandlers};
use language::{
    LanguageId, LanguageServerCatalog, LanguageServerSpec, ListLanguageServersQuery,
    OpenLanguageDocumentCommand,
};
use serde_json::json;
use shared::SystemClock;
use test_support::{scratch_dir, trusting_everything};

use crate::support::{Bridge, fixtures_dir};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn initialize_round_trips_through_the_bridge() {
    let bridge = Bridge::new(&[]);
    let (id, client) = bridge.start();

    let response = bridge.request(&id, &client, 1, "initialize");

    assert_eq!(response["result"]["capabilities"]["hoverProvider"], true);
    assert_eq!(response["result"]["serverInfo"]["name"], "fake-lsp");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn the_server_runs_in_the_root_with_its_args() {
    let bridge = Bridge::new(&["--flag"]);
    let (id, client) = bridge.start();

    let info = bridge.request(&id, &client, 1, "test/info");

    assert_eq!(info["result"]["cwd"], bridge.root.display().to_string());
    assert_eq!(info["result"]["args"], json!(["--flag"]));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn the_server_gets_the_given_environment_and_nothing_else() {
    // The login shell's environment: its `PATH` finds the server and `#!/usr/bin/env python3`.
    let path = format!("{}:/usr/local/bin:/usr/bin:/bin", fixtures_dir().display());
    let bridge = Bridge::with_environment(vec![
        ("PATH".to_owned(), path),
        ("TACK_LSP_MARKER".to_owned(), "login".to_owned()),
    ]);
    let (id, client) = bridge.start();

    let info = bridge.request(&id, &client, 1, "test/info");

    assert_eq!(info["result"]["marker"], "login");
    assert_eq!(
        info["result"]["home"],
        serde_json::Value::Null,
        "the app's own environment is not inherited"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn frames_are_split_and_joined_correctly() {
    let bridge = Bridge::new(&[]);
    let (id, client) = bridge.start();

    // Two messages in one write, then one split across writes with a Content-Type header.
    bridge.send(&id, &json!({ "jsonrpc": "2.0", "method": "test/burst" }));
    client.wait_for("the third burst message", |message| {
        message["params"]["n"] == 3
    });

    let burst: Vec<i64> = client
        .messages()
        .iter()
        .filter(|message| message["method"] == "test/burst")
        .filter_map(|message| message["params"]["n"].as_i64())
        .collect();
    assert_eq!(burst, vec![1, 2, 3]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn content_length_counts_bytes_not_characters() {
    let bridge = Bridge::new(&[]);
    let (id, client) = bridge.start();
    let text = "año ✓ 漢字 🚀";

    bridge.send(
        &id,
        &json!({ "jsonrpc": "2.0", "method": "test/echo", "params": { "text": text } }),
    );

    let echoed = client.wait_for("the echo", |message| message["method"] == "test/echoed");
    assert_eq!(echoed["params"]["text"], text);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_reconnecting_editor_is_answered_without_a_second_initialize() {
    let bridge = Bridge::new(&[]);
    let (id, first) = bridge.start();
    bridge.request(&id, &first, 1, "initialize");
    bridge.send(
        &id,
        &json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }),
    );

    // The webview reloaded: the editor opens its document again and reconnects.
    let again = bridge.open("fake", "main.fake");
    assert_eq!(again["started"], false);
    let second = bridge.connect(&id);
    let reply = bridge.request(&id, &second, 0, "initialize");
    bridge.send(
        &id,
        &json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }),
    );
    // A request after the handshake proves the server got everything before it.
    bridge.request(&id, &second, 2, "test/info");

    assert_eq!(reply["result"]["capabilities"]["hoverProvider"], true);
    assert_eq!(
        bridge.methods(),
        vec!["initialize", "initialized", "test/info"]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_server_that_crashes_is_reported_and_forgotten() {
    let bridge = Bridge::new(&[]);
    let (id, client) = bridge.start();

    bridge.send(&id, &json!({ "jsonrpc": "2.0", "method": "test/crash" }));

    assert_eq!(client.exit(), Some(3));
    assert!(
        bridge
            .handlers
            .list_language_servers
            .handle(ListLanguageServersQuery)
            .is_empty()
    );
    assert_eq!(bridge.open("fake", "main.fake")["started"], true);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_server_missing_from_the_search_path_is_reported_with_its_install_command() {
    let scratch = scratch_dir();
    let root = scratch.path();
    let catalog = LanguageServerCatalog::empty().with_server(LanguageServerSpec::new(
        vec![LanguageId::new("ghost").expect("id")],
        "ghost-language-server",
        Vec::new(),
        "npm install -g ghost-language-server",
    ));
    // The search path is the fixtures dir: the fake server is there, this one is not.
    let handlers = LanguageHandlers::with_search_path(
        Arc::new(SystemClock),
        LanguageConfig {
            catalog,
            ..LanguageConfig::default()
        },
        fixtures_dir(),
        trusting_everything(),
    );

    let view = handlers
        .open_language_document
        .handle(OpenLanguageDocumentCommand {
            root: root.display().to_string(),
            language_id: "ghost".to_owned(),
            path: root.join("a.ghost").display().to_string(),
        })
        .expect("opened");

    assert_eq!(
        serde_json::to_value(view).expect("json"),
        json!({
            "status": "notInstalled",
            "languageId": "ghost",
            "program": "ghost-language-server",
            "installCommand": "npm install -g ghost-language-server",
        })
    );
    assert!(
        handlers
            .list_language_servers
            .handle(ListLanguageServersQuery)
            .is_empty()
    );
}
