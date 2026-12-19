use std::error::Error;
use std::io;

use shared::FailureCause;
use terminals::{
    KillTerminalCommand, TerminalCommandError, TerminalError, TerminalErrorKind, TerminalId,
};

use crate::fakes::{fixture, output, start_command};

/// Every error of `error`'s cause chain, outermost first (itself excluded).
fn causes<'a>(error: &'a (dyn Error + 'static)) -> Vec<&'a (dyn Error + 'static)> {
    let mut causes = Vec::new();
    let mut next = error.source();
    while let Some(cause) = next {
        causes.push(cause);
        next = cause.source();
    }
    causes
}

/// The I/O error `error`'s chain carries, when one of its causes holds it.
fn io_cause<'a>(error: &'a (dyn Error + 'static)) -> Option<&'a io::Error> {
    causes(error)
        .into_iter()
        .filter_map(|cause| cause.downcast_ref::<FailureCause>())
        .find_map(FailureCause::downcast_ref::<io::Error>)
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_pty_failure_keeps_its_io_error_in_the_cause_chain() {
    let fixture = fixture();
    let disk = io::Error::new(io::ErrorKind::PermissionDenied, "no pty for you");
    *fixture.host.fail_spawn.lock().expect("lock") = Some(TerminalError::pty(disk));

    let failed = fixture
        .handlers
        .start_terminal
        .handle(start_command(), output())
        .expect_err("the host refused");

    let cause = io_cause(&failed).expect("the I/O error is in the chain");
    assert_eq!(cause.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(cause.to_string(), "no pty for you");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_command_failure_tells_the_cause() {
    let fixture = fixture();
    *fixture.host.fail_spawn.lock().expect("lock") =
        Some(TerminalError::pty(io::Error::other("no pty for you")));
    let failed = fixture
        .handlers
        .start_terminal
        .handle(start_command(), output())
        .expect_err("the host refused");

    let reported = TerminalCommandError::from(failed);

    assert_eq!(reported.kind, TerminalErrorKind::Pty);
    assert!(
        reported.message.contains("no pty for you"),
        "{}",
        reported.message
    );
}

#[test]
fn not_found_names_the_terminal_by_its_id() {
    let fixture = fixture();
    let typed = TerminalId::new();

    let result = fixture.handlers.kill_terminal.handle(KillTerminalCommand {
        terminal_id: typed.to_string(),
    });

    assert_eq!(result, Err(TerminalError::NotFound(typed)));
}
