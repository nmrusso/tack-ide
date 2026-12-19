use std::time::{Duration, Instant};

use language::{LanguageServerLimits, StopAllLanguageServersCommand, StopLanguageServerCommand};
use serde_json::json;

use crate::support::{Bridge, Received, is_alive, is_gone_soon, pid_of};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn stopping_asks_the_server_to_shut_down_and_exit() {
    let bridge = Bridge::new(&[]);
    let (id, client) = bridge.start();
    let pid = bridge.server_pid(&id, &client);

    bridge
        .handlers
        .stop_language_server
        .handle(StopLanguageServerCommand { server_id: id })
        .expect("stopped");

    assert_eq!(client.exit(), Some(0));
    assert!(!is_alive(pid), "the server outlived its stop");
    assert_eq!(bridge.methods(), vec!["test/info", "shutdown", "exit"]);
    // The answer to the bridge's own `shutdown` never reaches the editor.
    assert!(
        client
            .messages()
            .iter()
            .all(|message| message["id"] != "tack-shutdown")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn closing_the_last_document_stops_the_server_after_the_grace() {
    let bridge = Bridge::with_limits(
        &[],
        LanguageServerLimits::new(Duration::from_millis(300), 6),
        Duration::from_millis(50),
    );
    let (id, client) = bridge.start();
    let pid = bridge.server_pid(&id, &client);

    bridge.close(&id, "main.fake");

    assert_eq!(client.exit(), Some(0));
    assert!(!is_alive(pid), "the server outlived its grace");
    assert_eq!(bridge.methods(), vec!["test/info", "shutdown", "exit"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_server_with_an_open_document_is_not_stopped_by_the_job() {
    let bridge = Bridge::with_limits(
        &[],
        LanguageServerLimits::new(Duration::from_millis(100), 6),
        Duration::from_millis(20),
    );
    let (id, client) = bridge.start();
    let pid = bridge.server_pid(&id, &client);

    // Many grace periods and job runs without any message.
    std::thread::sleep(Duration::from_millis(600));

    assert!(is_alive(pid), "a server with an open document was stopped");
    assert!(
        client
            .received()
            .iter()
            .all(|received| !matches!(received, Received::Exited(_)))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn stopping_all_kills_a_server_that_ignores_exit_and_its_helpers() {
    let bridge = Bridge::new(&["--stubborn"]);
    let (id, client) = bridge.start();
    let pid = bridge.server_pid(&id, &client);
    let helper = pid_of(&bridge.request(&id, &client, 1, "test/spawnChild"));
    assert!(is_alive(pid) && is_alive(helper));

    let started = Instant::now();
    let stopped = bridge
        .handlers
        .stop_all_language_servers
        .handle(StopAllLanguageServersCommand);

    // It returns only once the server is gone: the app may exit right after it.
    assert_eq!(stopped, 1);
    assert!(!is_alive(pid), "the stubborn server outlived stop_all");
    assert!(
        is_gone_soon(helper),
        "the server's helper outlived stop_all"
    );
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(
        bridge
            .handlers
            .stop_all_language_servers
            .handle(StopAllLanguageServersCommand),
        0
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_server_that_exits_by_itself_takes_its_helpers_with_it() {
    let bridge = Bridge::new(&[]);
    let (id, client) = bridge.start();
    let helper = pid_of(&bridge.request(&id, &client, 1, "test/spawnChild"));

    // The editor ends the server itself.
    bridge.request(&id, &client, 2, "shutdown");
    bridge.send(&id, &json!({ "jsonrpc": "2.0", "method": "exit" }));

    assert_eq!(client.exit(), Some(0));
    assert!(is_gone_soon(helper), "the helper outlived its server");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn stopping_kills_a_server_that_ignores_exit_and_its_helpers() {
    let bridge = Bridge::new(&["--stubborn"]);
    let (id, client) = bridge.start();
    let pid = bridge.server_pid(&id, &client);
    let helper = pid_of(&bridge.request(&id, &client, 1, "test/spawnChild"));
    assert!(is_alive(pid) && is_alive(helper));

    bridge
        .handlers
        .stop_language_server
        .handle(StopLanguageServerCommand { server_id: id })
        .expect("stopped");

    // Killed after the grace: the waiter reports it (killed by a signal, no exit code).
    assert_eq!(client.exit(), None);
    assert!(is_gone_soon(pid), "the stubborn server outlived its stop");
    assert!(
        is_gone_soon(helper),
        "the server's helper outlived its stop"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn stopping_all_kills_a_server_still_inside_its_stop_grace() {
    let bridge = Bridge::new(&["--stubborn"]);
    let (id, client) = bridge.start();
    let pid = bridge.server_pid(&id, &client);
    let helper = pid_of(&bridge.request(&id, &client, 1, "test/spawnChild"));
    bridge
        .handlers
        .stop_language_server
        .handle(StopLanguageServerCommand { server_id: id })
        .expect("stopped");

    // The app quits while that stop still waits out its grace.
    let stopped = bridge
        .handlers
        .stop_all_language_servers
        .handle(StopAllLanguageServersCommand);

    // It returns only once that server is gone too: the app may exit right after it.
    assert_eq!(stopped, 1);
    assert!(
        !is_alive(pid),
        "a server inside its stop grace outlived stop_all"
    );
    assert!(
        is_gone_soon(helper),
        "the server's helper outlived stop_all"
    );
}
