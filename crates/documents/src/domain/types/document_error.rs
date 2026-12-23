use thiserror::Error;

/// Everything that can go wrong in the Documents module (inputs, rules and its ports).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DocumentError {
    #[error("invalid id `{0}`")]
    InvalidId(String),
    #[error("session {0} not found")]
    SessionNotFound(String),
    /// Not a path at all (empty, too long, control characters, another scheme than `file:`).
    #[error("`{0}` is not a path")]
    InvalidPath(String),
    /// A path of another machine is never touched: asking for it would already reach it.
    #[error("`{0}` is a network path")]
    NetworkPath(String),
    #[error("`{0}` does not exist")]
    NotFound(String),
    /// A folder, a device, a pipe, or a link where the recorded file was.
    #[error("`{0}` is not a regular file")]
    NotAFile(String),
    /// The session does not have it: only what it wrote, named or printed can be opened.
    #[error("`{0}` is not a document of the session")]
    NotRecorded(String),
    /// Opening it with the system could run it: it is no known kind of document, or it starts as a
    /// program.
    #[error("`{0}` is not a document the system can safely open")]
    Executable(String),
    #[error("`{path}` could not be read: {reason}")]
    Unreadable { path: String, reason: String },
    #[error("`{path}` could not be opened: {reason}")]
    OpenFailed { path: String, reason: String },
    #[error("`{path}` could not be shown in its folder: {reason}")]
    RevealFailed { path: String, reason: String },
    /// The folder a Codex session works in could not be followed or listed.
    #[error("the changes in `{folder}` could not be followed: {reason}")]
    WatchFailed { folder: String, reason: String },
    /// The database only accepts reads: nothing can be saved on this run.
    #[error("the documents cannot be saved: the database is read-only")]
    StorageReadOnly,
    #[error("the documents cannot be saved: {0}")]
    Storage(String),
}
