//! A failure of a port keeps its cause: the I/O error is in the module error's `source()` chain
//! and in the message the command reports.

use std::error::Error;
use std::io;

use assist::{AssistCommandError, AssistErrorKind, AssistFailure, AssistFailureKind};

use crate::fakes::{FakeFiles, World};
use crate::start_assist::edit;

/// The first I/O error in `error`'s cause chain (itself included).
fn io_cause<'a>(error: &'a (dyn Error + 'static)) -> Option<&'a io::Error> {
    std::iter::successors(Some(error), |error| (*error).source())
        .find_map(|error| error.downcast_ref::<io::Error>())
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_mention_that_cannot_be_read_keeps_the_io_error_as_its_cause() {
    let files = FakeFiles::with(&[("src/lib.rs", "fn main() {}\n")]);
    files.unreadable("secret.md", io::ErrorKind::PermissionDenied);
    let world = World::with_files(files);
    let mut command = edit("x");
    command.mentions = vec!["secret.md".to_owned()];

    let error = world
        .handlers
        .start_assist
        .handle(command)
        .expect_err("unreadable");

    let cause = io_cause(&error).expect("the I/O error is in the cause chain");
    assert_eq!(cause.kind(), io::ErrorKind::PermissionDenied);
    assert!(
        !error.to_string().contains("the disk said no"),
        "the error describes only itself: {error}"
    );
    let reported = AssistCommandError::from(error);
    assert_eq!(reported.kind, AssistErrorKind::UnusableMention);
    assert_eq!(
        reported.message,
        "`secret.md` cannot be used as context: the disk said no"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_cli_that_cannot_be_spawned_keeps_the_io_error_as_its_cause() {
    let world = World::new();
    world.claude.refuse_because(
        AssistFailure::new(
            AssistFailureKind::Failed,
            "Claude Code could not be started",
        ),
        io::Error::new(io::ErrorKind::PermissionDenied, "permission denied"),
    );

    let error = world
        .handlers
        .start_assist
        .handle(edit("x"))
        .expect_err("not started");

    let cause = io_cause(&error).expect("the I/O error is in the cause chain");
    assert_eq!(cause.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(error.to_string(), "Claude Code could not be started");
    let reported = AssistCommandError::from(error);
    assert_eq!(reported.kind, AssistErrorKind::Failed);
    assert_eq!(
        reported.message,
        "Claude Code could not be started: permission denied"
    );
}
