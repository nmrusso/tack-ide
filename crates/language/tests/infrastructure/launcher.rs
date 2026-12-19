use std::time::{Duration, Instant};

use language::{OpenLanguageDocumentCommand, StopLanguageServerCommand};
use serde_json::json;
use test_support::scratch_dir;

use crate::support::{Bridge, is_alive};

/// Far below the launcher's one-second grace a stubborn server is given before it is killed.
const PROMPTLY: Duration = Duration::from_millis(500);

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_server_being_ended_does_not_block_messages_to_another() {
    // Stubborn servers ignore `exit`: ending one waits out the whole grace.
    let bridge = Bridge::new(&["--stubborn"]);
    let (ending, ending_client) = bridge.start();
    let ending_pid = bridge.server_pid(&ending, &ending_client);
    let other_scratch = scratch_dir();
    let other_root = other_scratch.path();
    let view = bridge
        .handlers
        .open_language_document
        .handle(OpenLanguageDocumentCommand {
            root: other_root.display().to_string(),
            language_id: "fake".to_owned(),
            path: other_root.join("main.fake").display().to_string(),
        })
        .expect("opened");
    let view = serde_json::to_value(view).expect("json");
    let other = view["server"]["id"].as_str().expect("id").to_owned();
    let other_client = bridge.connect(&other);

    bridge
        .handlers
        .stop_language_server
        .handle(StopLanguageServerCommand { server_id: ending })
        .expect("stopped");
    let sending = Instant::now();
    bridge.send(
        &other,
        &json!({ "jsonrpc": "2.0", "id": 7, "method": "test/info", "params": {} }),
    );
    let sent_in = sending.elapsed();

    assert!(
        is_alive(ending_pid),
        "the stubborn server ended before its grace"
    );
    assert!(sent_in < PROMPTLY, "sending waited {sent_in:?}");
    other_client.response(json!(7));
}
