use thiserror::Error;

/// Everything that can go wrong in the Pulls module (inputs and git). What the code host
/// answers is never an error: it is a `HostAnswer`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PullsError {
    #[error("the folder must be an absolute path, got `{0}`")]
    RelativePath(String),
    /// The folder is no open project's nor a live session's.
    #[error("`{0}` is not an open project's folder nor a session's")]
    UnknownRoot(String),
    /// Git could not say which worktree or branch a folder is on.
    #[error("{0}")]
    Git(String),
}
