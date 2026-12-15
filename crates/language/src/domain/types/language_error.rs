use thiserror::Error;

/// Everything that can go wrong in the Language module (inputs and the process port).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LanguageError {
    #[error("invalid language id `{0}`: use lowercase letters, digits, `-`, `_` or `.` (1 to 64)")]
    InvalidLanguage(String),
    #[error("the root must be an absolute path, got `{0}`")]
    RelativeRoot(String),
    /// The root is no open project's folder nor a live session's.
    #[error("`{0}` is not an open project's folder nor a session's")]
    UnknownRoot(String),
    #[error("the document must be an absolute path, got `{0}`")]
    RelativeDocument(String),
    #[error("invalid id `{0}`")]
    InvalidId(String),
    #[error("language server {0} not found")]
    NotFound(String),
    #[error("language server {0} is not running")]
    NotRunning(String),
    #[error("language server process failure: {0}")]
    Process(String),
    /// Every server was stopped (the app is exiting): none starts any more.
    #[error("language servers are shutting down")]
    ShuttingDown,
}
