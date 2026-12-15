use std::error::Error;

use thiserror::Error;

use crate::domain::model::terminal::TerminalId;
use shared::FailureCause;

/// Everything that can go wrong in the Terminal module (domain rules, inputs and the PTY port).
/// A PTY failure keeps its cause (`Error::source`); its message describes only itself.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TerminalError {
    #[error("invalid terminal size {cols}x{rows}: columns and rows go from 1 to {max}")]
    InvalidSize { cols: u16, rows: u16, max: u16 },
    #[error("the working directory must be an absolute path, got `{0}`")]
    RelativeWorkingDirectory(String),
    #[error("invalid id `{0}`")]
    InvalidId(String),
    #[error("terminal {0} not found")]
    NotFound(TerminalId),
    #[error("terminal {0} is not running")]
    NotRunning(TerminalId),
    #[error("pty failure")]
    Pty(#[source] FailureCause),
}

impl TerminalError {
    /// The PTY could not do it, because of `failure`.
    pub fn pty(failure: impl Error + Send + Sync + 'static) -> Self {
        Self::Pty(FailureCause::new(failure))
    }
}
