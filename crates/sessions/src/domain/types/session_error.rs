use thiserror::Error;

use crate::domain::model::session_set::SessionSetId;
use crate::domain::types::input_blocker::InputBlocker;
use crate::domain::types::launch_failure::LaunchFailure;
use crate::domain::types::restore_blocker::RestoreBlocker;
use shared::FailureCause;
use shared::SessionId;

/// Everything that can go wrong in the Session module (inputs, rules and its ports). A failure
/// of a port (storage, terminal, worktree) keeps its cause (`Error::source`); its message
/// describes only itself.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SessionError {
    #[error("invalid id `{0}`")]
    InvalidId(String),
    #[error("a session name cannot be empty")]
    EmptyName,
    #[error("a session name has at most {max} characters")]
    NameTooLong { max: usize },
    #[error("session {0} not found")]
    SessionNotFound(SessionId),
    #[error("project {0} is not open")]
    ProjectNotOpen(String),
    #[error("session {0} is closed")]
    SessionClosed(String),
    #[error("session {0} is still starting")]
    StillStarting(String),
    #[error("a session set name cannot be empty")]
    EmptySessionSetName,
    #[error("a session set name has at most {max} characters")]
    SessionSetNameTooLong { max: usize },
    #[error("session set {0} not found")]
    SessionSetNotFound(SessionSetId),
    /// A set needs at least one open session of its project.
    #[error("a session set needs at least one open session")]
    EmptySessionSet,
    #[error("session {session_id} is not of project {project_id}")]
    SessionOfAnotherProject {
        session_id: String,
        project_id: String,
    },
    #[error("session {0} is listed more than once")]
    DuplicateSession(String),
    #[error("session {session_id} cannot be restored: {reason}")]
    NotRestorable {
        session_id: String,
        reason: RestoreBlocker,
    },
    #[error("session {0} is already bound to another CLI session")]
    ProviderSessionAlreadyBound(String),
    /// `cause`: what failed underneath, when something did. `failure` is what the session
    /// saves and shows; with a cause, its reason is the cause's text, so the message leaves it
    /// to the cause.
    #[error("the session could not start{}", launch_detail(.failure, .cause.as_ref()))]
    LaunchFailed {
        failure: LaunchFailure,
        #[source]
        cause: Option<FailureCause>,
    },
    #[error("invalid launch options: {0}")]
    InvalidLaunchOptions(String),
    /// An extra launch argument repeats a flag the app passes itself (session id, resume,
    /// hooks); it names that flag.
    #[error("`{0}` is set by the app and cannot be an extra argument")]
    ReservedLaunchArgument(String),
    #[error("invalid worktree name `{0}`")]
    InvalidWorktreeName(String),
    /// A worktree folder or branch with that name exists already.
    #[error("the worktree name `{0}` is taken")]
    WorktreeNameTaken(String),
    /// A folder the project's worktrees are created through is a link (the link's path): nothing
    /// was created.
    #[error("`{0}` is a link: worktrees are only created in the project's own folders")]
    WorktreesFolderLinked(String),
    /// Git put the session's worktree outside the project (its folder), where it is left; there
    /// is no session.
    #[error("the worktree was created outside the project, in `{0}`")]
    WorktreeOutsideProject(String),
    /// The session's worktree could not be created (not a git repository, git failed).
    #[error("the session's worktree could not be created")]
    WorktreeFailed(#[source] FailureCause),
    /// Its CLI cannot take a message now (`blocker` says why).
    #[error("session {session_id} cannot take a message: {blocker}")]
    InputRefused {
        session_id: String,
        blocker: InputBlocker,
    },
    /// Writing to its terminal failed.
    #[error("the message could not be written to the session's terminal")]
    InputFailed(#[source] FailureCause),
    #[error("the session's terminal could not be stopped")]
    StopFailed(#[source] FailureCause),
    /// The database only accepts reads (written by a newer app, or it failed to open): nothing
    /// can be saved on this run.
    #[error("the change cannot be saved: the database is read-only")]
    StorageReadOnly,
    #[error("the change cannot be saved")]
    Storage(#[source] FailureCause),
}

impl SessionError {
    /// The CLI could not start, for a reason the session tells by itself (no cause underneath).
    pub fn launch_failed(failure: LaunchFailure) -> Self {
        Self::LaunchFailed {
            failure,
            cause: None,
        }
    }
}

/// `: <failure>` when the failure tells why by itself; nothing when a cause does.
fn launch_detail(failure: &LaunchFailure, cause: Option<&FailureCause>) -> String {
    match (failure, cause) {
        (LaunchFailure::SpawnFailed { .. }, Some(_)) => String::new(),
        _ => format!(": {failure}"),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::io;
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn a_launch_failure_tells_its_reason_unless_a_cause_does() {
        let missing = SessionError::launch_failed(LaunchFailure::CwdMissing {
            path: PathBuf::from("/gone"),
        });
        let spawn = SessionError::LaunchFailed {
            failure: LaunchFailure::spawn_failed("pty failure: no pty"),
            cause: Some(FailureCause::new(io::Error::other("no pty"))),
        };

        assert_eq!(
            missing.to_string(),
            "the session could not start: the folder /gone does not exist"
        );
        assert!(missing.source().is_none());
        assert_eq!(spawn.to_string(), "the session could not start");
        assert_eq!(
            spawn.source().map(ToString::to_string).as_deref(),
            Some("no pty")
        );
    }

    #[test]
    fn a_port_failure_describes_itself_and_keeps_its_cause() {
        let storage = SessionError::Storage(FailureCause::new(io::Error::other("disk full")));

        assert_eq!(storage.to_string(), "the change cannot be saved");
        assert_eq!(
            storage.source().map(ToString::to_string).as_deref(),
            Some("disk full")
        );
    }
}
