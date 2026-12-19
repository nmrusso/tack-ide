//! The job that stops servers whose grace ran out: building the handlers starts nothing; the job
//! runs from `start_unused_server_check` until it is stopped.

use std::time::Duration;

use language::LanguageServerLimits;

use crate::support::{Bridge, is_alive};

const GRACE: Duration = Duration::from_millis(100);
const CHECK_EVERY: Duration = Duration::from_millis(20);
/// Many grace periods and check intervals.
const PLENTY: Duration = Duration::from_millis(600);

fn bridge_without_check() -> Bridge {
    Bridge::without_unused_check(LanguageServerLimits::new(GRACE, 6), CHECK_EVERY)
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn building_the_handlers_starts_no_unused_server_check() {
    let bridge = bridge_without_check();
    let (id, client) = bridge.start();
    let pid = bridge.server_pid(&id, &client);

    bridge.close(&id, "main.fake");
    std::thread::sleep(PLENTY);

    assert!(is_alive(pid), "a check ran though none was started");
    assert_eq!(bridge.methods(), vec!["test/info"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn the_started_check_stops_a_server_whose_grace_ran_out() {
    let bridge = bridge_without_check();
    let (id, client) = bridge.start();
    let pid = bridge.server_pid(&id, &client);
    bridge.close(&id, "main.fake");

    let _check = bridge
        .handlers
        .start_unused_server_check()
        .expect("the check starts");

    assert_eq!(client.exit(), Some(0));
    assert!(!is_alive(pid), "the server outlived its grace");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_stopped_check_stops_no_more_servers() {
    let bridge = bridge_without_check();
    let check = bridge
        .handlers
        .start_unused_server_check()
        .expect("the check starts");
    let (id, client) = bridge.start();
    let pid = bridge.server_pid(&id, &client);

    check.stop();
    check.stop();
    bridge.close(&id, "main.fake");
    std::thread::sleep(PLENTY);

    assert!(is_alive(pid), "a stopped check still stopped a server");
}
