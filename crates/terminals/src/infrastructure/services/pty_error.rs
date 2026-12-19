use std::error::Error;
use std::io;
use std::path::PathBuf;

use thiserror::Error;

use crate::domain::types::terminal_error::TerminalError;

/// A library failure as `portable-pty` hands it over (its errors convert into a boxed error,
/// their own causes kept).
type PtyLibraryError = Box<dyn Error + Send + Sync + 'static>;

/// What `PortablePtyHost` fails with, each with the failure behind it. Mapped once, at the
/// port, to `TerminalError::Pty` (the cause kept).
#[derive(Debug, Error)]
pub(crate) enum PtyError {
    #[error("the working directory {} does not exist", .0.display())]
    MissingWorkingDirectory(PathBuf),
    #[error("cannot open a pty")]
    Open(#[source] PtyLibraryError),
    #[error("cannot start the process")]
    Spawn(#[source] PtyLibraryError),
    /// Windows: a batch file (`claude.cmd`) and an argument `cmd.exe` would read as a command
    /// of its own (`batch_file_arguments`).
    #[cfg(windows)]
    #[error(
        "{program} is a batch file, and argument {position} holds characters cmd.exe would run"
    )]
    UnsafeBatchArgument { program: String, position: usize },
    #[error("cannot connect to the pty")]
    Connect(#[source] PtyLibraryError),
    #[error("cannot resize the pty")]
    Resize(#[source] PtyLibraryError),
    #[error("cannot start a pty thread")]
    Thread(#[source] io::Error),
    #[error("the pty waiter stopped")]
    WaiterStopped,
}

impl From<PtyError> for TerminalError {
    fn from(error: PtyError) -> Self {
        Self::pty(error)
    }
}
