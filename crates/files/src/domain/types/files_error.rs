use thiserror::Error;

/// Everything that can go wrong in the Files module (inputs, rules and the filesystem ports).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FilesError {
    #[error("the root must be an absolute path, got `{0}`")]
    RelativeRoot(String),
    #[error("invalid name `{name}`: {reason}")]
    InvalidName { name: String, reason: String },
    #[error("`{0}` does not exist")]
    NotFound(String),
    #[error("`{0}` is not an open project's folder nor a session's")]
    UnknownRoot(String),
    #[error("`{0}` is outside the root folder")]
    OutsideRoot(String),
    #[error("`{0}` already exists")]
    AlreadyExists(String),
    #[error("`{0}` is not a folder")]
    NotADirectory(String),
    #[error("`{0}` is not a file")]
    NotAFile(String),
    #[error("the root folder `{0}` itself cannot be renamed, moved or deleted")]
    RootNotModifiable(String),
    #[error("cannot move `{from}` into `{into}`, which is inside it")]
    MoveIntoItself { from: String, into: String },
    #[error("`{path}` is larger than {limit} bytes ({size} bytes)")]
    TooLarge { path: String, size: u64, limit: u64 },
    #[error("`{0}` changed on disk since it was read")]
    FileChangedSinceRead(String),
    #[error("cannot access `{path}`: {reason}")]
    Io { path: String, reason: String },
    #[error("cannot move `{path}` to the trash: {reason}")]
    Trash { path: String, reason: String },
    #[error("cannot watch `{root}`: {reason}")]
    Watch { root: String, reason: String },
    #[error("cannot show `{path}` in the file manager: {reason}")]
    Reveal { path: String, reason: String },
}
