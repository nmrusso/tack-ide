use thiserror::Error;

/// Everything that can go wrong in the Changes module (inputs, rules and the git port).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ChangesError {
    #[error("the directory must be an absolute path, got `{0}`")]
    RelativePath(String),
    #[error("`{0}` does not exist")]
    DirectoryNotFound(String),
    /// The folder is no open project's nor a live session's.
    #[error("`{0}` is not an open project's folder nor a session's")]
    UnknownRoot(String),
    #[error("`{0}` is not inside a git repository")]
    NotAGitRepository(String),
    #[error("invalid file path `{path}`: {reason}")]
    InvalidPath { path: String, reason: String },
    #[error("`{0}` is outside the worktree")]
    PathOutsideWorktree(String),
    #[error("invalid branch name `{0}`")]
    InvalidBranchName(String),
    #[error("invalid revision `{0}`")]
    InvalidRevision(String),
    #[error("revision `{0}` not found")]
    RevisionNotFound(String),
    #[error("branch `{0}` not found")]
    BaseBranchNotFound(String),
    #[error("`{0}` is not a worktree of this repository")]
    WorktreeNotFound(String),
    #[error("cannot run git: {0}")]
    GitUnavailable(String),
    #[error("`git {command}` did not finish within {millis} ms")]
    GitTimedOut { command: String, millis: u128 },
    #[error("`git {command}` failed: {message}")]
    GitFailed { command: String, message: String },
    /// The read needs something that only runs in a folder the user trusts, and the one opened is
    /// not: the fetch of an object missing from a partial clone. Trusting it is the way out.
    #[error(
        "`git {command}` needs an object this partial clone does not have, and missing objects are only fetched in a folder you trust"
    )]
    NeedsTrust { command: String },
    /// As `NeedsTrust`, when the folder opened is trusted but this other worktree is in a project
    /// of its own that is not: trusting that one is the way out.
    #[error(
        "`{0}` needs objects this partial clone does not have, and it is in a project you do not trust"
    )]
    WorktreeNotTrusted(String),
    #[error("cannot read `{path}`: {reason}")]
    Inaccessible { path: String, reason: String },
    /// The git state of a worktree cannot be watched (its git dir is unreadable, the watcher
    /// refused).
    #[error("cannot watch `{path}`: {reason}")]
    Watch { path: String, reason: String },
}
