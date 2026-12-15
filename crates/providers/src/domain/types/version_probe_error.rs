use std::io;

use thiserror::Error;

/// Why `<binary> --version` gave no version. The I/O failures keep their `io::Error` as the
/// cause (`source()`), not in `Display` (render both with `shared::error_chain`).
#[derive(Debug, Error)]
pub enum VersionProbeError {
    #[error("`--version` did not answer within {millis} ms")]
    TimedOut { millis: u128 },
    #[error("`--version` could not start")]
    CannotStart(#[source] io::Error),
    #[error("the output of `--version` could not be read")]
    OutputUnreadable(#[source] io::Error),
    /// It exited unsuccessfully; carries its exit status as the OS describes it.
    #[error("`--version` exited with {0}")]
    Exited(String),
    #[error("`--version` printed nothing")]
    NoOutput,
}
