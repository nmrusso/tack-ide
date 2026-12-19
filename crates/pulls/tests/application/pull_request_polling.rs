//! The polling job: where work is once, then the due pull requests every tick; stopping it never
//! waits for a refresh under way (its `gh` calls may take seconds; quitting must not).

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use test_support::{TIMEOUT, eventually};

use crate::fakes::{LOGIN, Module, thread_exists};

const THREAD: &str = "pulls-polling";

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "reads thread states in /proc, Linux only"
)]
#[test]
fn it_syncs_then_refreshes_and_stopping_does_not_wait_for_a_refresh_under_way() {
    let module = Module::new();
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module.locations.set(&[LOGIN.as_str()]);
    module.host.hold();

    let polling = module
        .handlers
        .start_polling(Duration::from_millis(1))
        .expect("started");
    // Synced first (the branch is tracked), then a refresh asks the host about it.
    module.host.wait_for_in_flight(1);
    assert_eq!(module.host.calls(), ["login"]);

    // On a thread of its own: a stop that waited for the held refresh would never return.
    let (returned, stopped) = mpsc::channel();
    thread::spawn(move || {
        polling.stop();
        drop(polling);
        returned.send(()).ok();
    });
    assert_eq!(stopped.recv_timeout(TIMEOUT), Ok(()));

    module.host.open();
    assert!(
        eventually(TIMEOUT, || !thread_exists(THREAD)),
        "the job's thread outlived its last refresh"
    );
    assert_eq!(module.host.calls(), ["login"]);
}
