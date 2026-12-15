use std::io;
use std::time::Duration;

/// Why a [`BoundedCommand`](crate::BoundedCommand) did not run to its end.
#[derive(Debug, thiserror::Error)]
pub enum BoundedCommandError {
    /// It could not be started (`ErrorKind::NotFound`: no such program).
    #[error("cannot start the process")]
    Start(#[source] io::Error),
    /// It (or something it started that holds its output) was still running at the deadline;
    /// its whole process group was killed. Carries the timeout it was given.
    #[error("did not finish within {} ms", .0.as_millis())]
    TimedOut(Duration),
    /// Its output could not be read.
    #[error("cannot read its output")]
    Output(#[source] io::Error),
}
