use std::thread;

use language::{LanguageError, StopAllLanguageServersCommand};

use crate::fakes::{
    EXIT, LauncherCall, MAIN_RS, OTHER_ROOT, ROOT, SHUTDOWN, fixture, open_command,
};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn asks_every_server_to_exit_then_ends_them_all_even_with_open_documents() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let first = fixture.ready(ROOT, "rust", MAIN_RS);
    let second = fixture.ready(OTHER_ROOT, "rust", "/work/other/main.rs");

    let stopped = fixture
        .handlers
        .stop_all_language_servers
        .handle(StopAllLanguageServersCommand);

    assert_eq!(stopped, 2);
    assert_eq!(
        fixture.launcher.calls(),
        vec![
            LauncherCall::Send(first, SHUTDOWN.to_owned()),
            LauncherCall::Send(first, EXIT.to_owned()),
            LauncherCall::Send(second, SHUTDOWN.to_owned()),
            LauncherCall::Send(second, EXIT.to_owned()),
            LauncherCall::StopAll,
        ]
    );
    assert!(fixture.live().is_empty());
}

/// The race: an open that takes its turn once the stop no longer waits for starts must not
/// start a server that outlives "all stopped".
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_open_after_the_stop_began_starts_no_server() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");

    fixture
        .handlers
        .stop_all_language_servers
        .handle(StopAllLanguageServersCommand);
    let opened = fixture
        .handlers
        .open_language_document
        .handle(open_command(ROOT, "rust", MAIN_RS));

    assert_eq!(opened.map(drop), Err(LanguageError::ShuttingDown));
    assert!(fixture.launcher.started_servers().is_empty());
    assert!(fixture.live().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_start_in_flight_when_the_stop_begins_is_waited_for_and_stopped() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");

    let (opened, stopped) = thread::scope(|scope| {
        let held = fixture.locator.hold("rust-analyzer");
        let opening = scope.spawn(|| fixture.open(ROOT, "rust", MAIN_RS));
        held.wait_entered(1);
        let stopping = scope.spawn(|| {
            fixture
                .handlers
                .stop_all_language_servers
                .handle(StopAllLanguageServersCommand)
        });
        held.release();
        (
            opening.join().expect("opened"),
            stopping.join().expect("stopped"),
        )
    });

    assert_eq!(opened["started"], true);
    assert_eq!(stopped, 1);
    assert_eq!(fixture.launcher.started_servers().len(), 1);
    assert!(fixture.live().is_empty());
}
