//! Locating and starting a server happen outside the lifecycle lock: other servers stay usable
//! meanwhile, and concurrent opens of one server share a single start.

use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::thread::{self, Scope};
use std::time::Duration;

use language::{
    LanguageError, ListLanguageServersQuery, SendToLanguageServerCommand, StopLanguageServerCommand,
};
use serde_json::{Value, json};
use test_support::TIMEOUT;

use crate::fakes::{LIB_RS, MAIN_RS, ROOT, fixture, open_command, server_id};

/// Lets a second open reach the start in flight before the first one goes on.
const SETTLE: Duration = Duration::from_millis(100);

/// Runs `call` on its own thread; fails unless it returns while the other server's lookup is
/// still held (a call that does not wait for it returns in microseconds; `TIMEOUT` only absorbs
/// a loaded machine).
fn returns_promptly<'scope, T: Send + 'scope>(
    scope: &'scope Scope<'scope, '_>,
    what: &str,
    call: impl FnOnce() -> T + Send + 'scope,
) -> T {
    let (done, returned) = mpsc::channel();
    scope.spawn(move || done.send(call()).ok());
    returned
        .recv_timeout(TIMEOUT)
        .unwrap_or_else(|_| panic!("{what} waited for another server being located"))
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn calls_to_a_server_do_not_wait_for_another_one_being_located() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    fixture.locator.install("bash-language-server");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);

    thread::scope(|scope| {
        let held = fixture.locator.hold("bash-language-server");
        let opening = scope.spawn(|| fixture.open(ROOT, "shellscript", "/work/repo/run.sh"));
        held.wait_entered(1);

        returns_promptly(scope, "send", || {
            fixture
                .handlers
                .send_to_language_server
                .handle(SendToLanguageServerCommand {
                    server_id: id.to_string(),
                    message: r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#.to_owned(),
                })
                .expect("sent");
        });
        returns_promptly(scope, "connect", || fixture.connect(id));
        returns_promptly(scope, "close", || fixture.close(id, MAIN_RS));
        returns_promptly(scope, "stop", || {
            fixture
                .handlers
                .stop_language_server
                .handle(StopLanguageServerCommand {
                    server_id: id.to_string(),
                })
                .expect("stopped");
        });

        held.release();
        assert_eq!(opening.join().expect("opened")["started"], true);
    });
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn two_concurrent_opens_of_one_server_start_it_once_and_both_documents_attach() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");

    let (first, second, located) = thread::scope(|scope| {
        let held = fixture.locator.hold("rust-analyzer");
        let first = scope.spawn(|| fixture.open(ROOT, "rust", MAIN_RS));
        held.wait_entered(1);
        let second = scope.spawn(|| fixture.open(ROOT, "rust", LIB_RS));
        thread::sleep(SETTLE);
        held.release();
        (
            first.join().expect("first opened"),
            second.join().expect("second opened"),
            held.entered(),
        )
    });

    assert_eq!(located, 1);
    assert_eq!(fixture.launcher.started_servers().len(), 1);
    assert_eq!(server_id(&first), server_id(&second));
    let mut started: Vec<&Value> = vec![&first["started"], &second["started"]];
    started.sort_by_key(|started| started.as_bool());
    assert_eq!(started, vec![&json!(false), &json!(true)]);
    let live = fixture
        .handlers
        .list_language_servers
        .handle(ListLanguageServersQuery);
    assert_eq!(live.len(), 1);
    assert_eq!(live[0].documents, vec![LIB_RS, MAIN_RS]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_open_that_joined_a_failed_start_gets_its_failure_without_starting_again() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let failure = LanguageError::Process("no such dir".to_owned());
    *fixture.launcher.fail_start.lock().expect("lock") = Some(failure.clone());
    let open = |path: &str| {
        fixture
            .handlers
            .open_language_document
            .handle(open_command(ROOT, "rust", path))
            .map(drop)
    };

    let (first, second) = thread::scope(|scope| {
        let held = fixture.locator.hold("rust-analyzer");
        let first = scope.spawn(|| open(MAIN_RS));
        held.wait_entered(1);
        let second = scope.spawn(|| open(LIB_RS));
        thread::sleep(SETTLE);
        held.release();
        (
            first.join().expect("first returned"),
            second.join().expect("second returned"),
        )
    });

    assert_eq!(first, Err(failure.clone()));
    assert_eq!(second, Err(failure));
    assert!(fixture.launcher.started_servers().is_empty());
    assert!(fixture.live().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_server_that_exits_while_starting_is_not_kept() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    fixture.launcher.exit_on_start.store(true, Ordering::SeqCst);

    let view = fixture.open(ROOT, "rust", MAIN_RS);

    assert_eq!(view["started"], true);
    assert!(fixture.live().is_empty());
    fixture
        .launcher
        .exit_on_start
        .store(false, Ordering::SeqCst);
    assert_eq!(fixture.open(ROOT, "rust", MAIN_RS)["started"], true);
    assert_eq!(fixture.live().len(), 1);
}
