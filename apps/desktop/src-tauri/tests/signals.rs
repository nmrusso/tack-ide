//! SIGTERM, SIGINT and SIGHUP skip `RunEvent::Exit`; the app catches them and only *requests*
//! the exit (the terminals are killed once, by the exit event). One test: these handlers are
//! process-wide, so parallel tests would steal each other's signals; for the same reason this is
//! a test binary of its own (not in `app/`).

// Unix signals: Windows has none of them (the app handles none there).
#![cfg(unix)]
#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

use tack_ide_lib::shutdown::{TerminationSignals, exit_on_termination_signals};

const TIMEOUT: Duration = Duration::from_secs(10);

fn send(flag: &str) {
    let sent = Command::new("kill")
        .args([flag, &std::process::id().to_string()])
        .status()
        .expect("kill runs");
    assert!(sent.success());
}

#[tokio::test]
async fn termination_signals_are_caught_and_request_the_exit() {
    let mut signals = TerminationSignals::listen().expect("signal handlers installed");
    for (flag, name) in [("-INT", "SIGINT"), ("-HUP", "SIGHUP"), ("-TERM", "SIGTERM")] {
        send(flag);
        let caught = tokio::time::timeout(TIMEOUT, signals.recv())
            .await
            .expect("signal caught in time");
        assert_eq!(caught, name);
    }

    let (requested, exit_requests) = mpsc::channel();
    exit_on_termination_signals(move |signal| {
        requested.send(signal).ok();
    })
    .expect("signal handlers installed");
    send("-TERM");

    assert_eq!(exit_requests.recv_timeout(TIMEOUT), Ok("SIGTERM"));
}
