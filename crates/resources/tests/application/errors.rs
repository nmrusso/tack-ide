//! A failure of a port keeps its cause: the I/O error is in the module error's `source()` chain
//! and in the message the command reports.

use std::error::Error;
use std::io;

use resources::{ResourceUsageQuery, ResourcesCommandError, ResourcesErrorKind};

use crate::fakes::fixture;

/// The first I/O error in `error`'s cause chain (itself included).
fn io_cause<'a>(error: &'a (dyn Error + 'static)) -> Option<&'a io::Error> {
    std::iter::successors(Some(error), |error| (*error).source())
        .find_map(|error| error.downcast_ref::<io::Error>())
}

#[test]
fn a_process_table_that_cannot_be_read_keeps_the_io_error_as_its_cause() {
    let fixture = fixture();
    fixture
        .stats
        .make_unreadable(io::ErrorKind::PermissionDenied);

    let error = fixture
        .handlers
        .resource_usage
        .handle(ResourceUsageQuery {})
        .expect_err("unreadable");

    let cause = io_cause(&error).expect("the I/O error is in the cause chain");
    assert_eq!(cause.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(
        error.to_string(),
        "process information is unavailable: cannot read `/proc`"
    );
    let reported = ResourcesCommandError::from(error);
    assert_eq!(reported.kind, ResourcesErrorKind::Unavailable);
    assert_eq!(
        reported.message,
        "process information is unavailable: cannot read `/proc`: the process table is gone"
    );
}
