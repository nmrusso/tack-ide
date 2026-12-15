use thiserror::Error;

/// Everything that can go wrong in the Project module (inputs, rules, the filesystem and the git ports).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProjectError {
    #[error("the project path must be absolute, got `{0}`")]
    RelativePath(String),
    #[error("`{0}` does not exist")]
    PathNotFound(String),
    #[error("`{0}` is not a folder")]
    NotADirectory(String),
    #[error("cannot open `{path}`: {reason}")]
    Inaccessible { path: String, reason: String },
    #[error("invalid id `{0}`")]
    InvalidId(String),
    #[error("project {0} not found")]
    ProjectNotFound(String),
    #[error("`{0}` is not inside a git repository")]
    NotAGitRepository(String),
    #[error("invalid worktree name `{0}`: use letters, digits, `-`, `_` or `.` (at most 64)")]
    InvalidWorktreeName(String),
    #[error(
        "invalid worktree name template `{0}`: only `{{session}}` and `{{provider}}` can be filled in"
    )]
    InvalidNameTemplate(String),
    #[error("unknown worktree mode `{0}`")]
    UnknownWorktreeMode(String),
    /// A worktree folder or a branch with that name exists already.
    #[error("the worktree name `{0}` is taken")]
    WorktreeNameTaken(String),
    /// A folder its worktrees are created through is a link (the link's path): nothing was
    /// created.
    #[error("`{0}` is a link: worktrees are only created in the project's own folders")]
    WorktreesFolderLinked(String),
    /// Git put the new worktree outside the project (its folder): a folder was swapped while git
    /// ran. It is left as it is.
    #[error("the worktree was created outside the project, in `{0}`")]
    WorktreeOutsideProject(String),
    #[error("git failed: {0}")]
    Git(String),
    /// The database only accepts reads (written by a newer app, or it failed to open): nothing
    /// can be saved on this run.
    #[error("the change cannot be saved: the database is read-only")]
    StorageReadOnly,
    #[error("the change cannot be saved: {0}")]
    Storage(String),
}
