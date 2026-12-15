use shared::{FailureCause, SharedError};
use thiserror::Error;

/// Everything that can go wrong in the Workflows module (profile, inputs, files, git, watching).
/// A failure of a port keeps its cause as its `source`; its message describes only itself (the
/// command boundary renders the whole chain).
#[derive(Debug, Error)]
pub enum WorkflowError {
    /// The request itself is wrong (relative root, bad path).
    #[error("{0}")]
    InvalidInput(String),
    /// The profile cannot be used as written (TOML syntax, missing or unknown keys, bad regex…).
    #[error("invalid workflow profile: {0}")]
    InvalidProfile(String),
    /// The profile was written for a newer version of the app.
    #[error(
        "the workflow profile is version {found}, this app understands up to version {supported}; update the app"
    )]
    UnsupportedVersion { found: i64, supported: u32 },
    /// Creating a profile where there already is one (the app never rewrites the user's profile).
    #[error("a workflow profile already exists at `{0}`")]
    ProfileAlreadyExists(String),
    /// The project has no workflow profile.
    #[error("the project has no workflow profile")]
    NoProfile,
    #[error("the workflow profile has no artifact `{0}`")]
    UnknownArtifact(String),
    #[error("artifact `{0}` is not a task list")]
    NotATaskList(String),
    /// A path variable has no value for this branch/session (e.g. `{ticket}` when the branch does
    /// not match the ticket rule).
    #[error("artifact `{artifact}` needs `{{{variable}}}`, which has no value here")]
    UnresolvedVariable { artifact: String, variable: String },
    /// The root is no open project's folder nor a live session's.
    #[error("`{0}` is not an open project's folder nor a session's")]
    UnknownRoot(String),
    #[error("`{0}` is not a path inside the project")]
    PathOutsideRoot(String),
    #[error("`{0}` does not exist")]
    NotFound(String),
    #[error("`{path}` is too large to show ({bytes} bytes)")]
    TooLarge { path: String, bytes: u64 },
    #[error("cannot read `{path}`")]
    Io {
        path: String,
        #[source]
        source: FailureCause,
    },
    #[error("git failed")]
    Git(#[source] FailureCause),
    #[error("cannot watch `{path}`")]
    Watch {
        path: String,
        #[source]
        source: FailureCause,
    },
    /// No open project has this id.
    #[error("no open project `{0}`")]
    UnknownProject(String),
    /// The project's repository has its own profile, which wins over the app's setting.
    #[error("the project's `{0}` wins over the app's setting: edit the file")]
    RepoProfileWins(String),
    /// The app's database only accepts reads (newer than the app, failed startup).
    #[error("the app's database is read-only")]
    StorageReadOnly,
    #[error("cannot use the app's database")]
    Storage(#[source] FailureCause),
    /// A kernel failure (a blocking task that panicked or was cancelled).
    #[error("internal failure")]
    Internal(#[from] SharedError),
}
