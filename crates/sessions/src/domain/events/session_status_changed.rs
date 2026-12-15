use crate::domain::types::session_status::SessionStatus;
use crate::domain::types::terminal_ref::TerminalRef;
use shared::SessionId;

/// A session's status changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionStatusChanged {
    pub session_id: SessionId,
    pub status: SessionStatus,
    /// Its live terminal from now on (`Session::live_terminal`): the new one when it becomes
    /// running (also after a restart), `None` otherwise.
    pub terminal: Option<TerminalRef>,
}

impl SessionStatusChanged {
    /// Its CLI started running (in a new terminal).
    pub fn started_running(&self) -> bool {
        matches!(self.status, SessionStatus::Running)
    }

    /// Its CLI no longer runs: it exited, failed, was interrupted, or is starting again (a
    /// restart launches a new CLI).
    pub fn stopped_running(&self) -> bool {
        !self.status.is_running()
    }

    /// Its agent now waits for the user (a permission, a question, a plan…).
    pub fn waits_for_user(&self) -> bool {
        matches!(self.status, SessionStatus::Waiting { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::types::launch_failure::LaunchFailure;
    use crate::domain::types::wait_reason::WaitReason;

    fn changed(status: SessionStatus) -> SessionStatusChanged {
        SessionStatusChanged {
            session_id: SessionId::new(),
            status,
            terminal: None,
        }
    }

    #[test]
    fn it_says_when_the_agent_waits_for_the_user() {
        assert!(
            changed(SessionStatus::Waiting {
                reason: WaitReason::Question
            })
            .waits_for_user()
        );
        assert!(!changed(SessionStatus::Working).waits_for_user());
        assert!(!changed(SessionStatus::Idle).waits_for_user());
    }

    #[test]
    fn it_says_when_its_cli_stopped_running() {
        for stopped in [
            SessionStatus::Exited { code: 1 },
            SessionStatus::Failed {
                failure: LaunchFailure::spawn_failed("no pty"),
            },
            SessionStatus::Interrupted,
            SessionStatus::Starting,
        ] {
            assert!(changed(stopped.clone()).stopped_running(), "{stopped:?}");
        }
        for running in [
            SessionStatus::Running,
            SessionStatus::Working,
            SessionStatus::Waiting {
                reason: WaitReason::Permission,
            },
            SessionStatus::Idle,
        ] {
            assert!(!changed(running.clone()).stopped_running(), "{running:?}");
        }
    }
}
