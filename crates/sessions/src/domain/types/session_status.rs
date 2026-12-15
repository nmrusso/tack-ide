use crate::domain::types::launch_failure::LaunchFailure;
use crate::domain::types::wait_reason::WaitReason;

/// Lifecycle of a session's CLI and what its agent is doing. Branch on its predicates (or
/// `Session`'s), not on its variants.
///
/// `Running`, `Working`, `Waiting` and `Idle` all mean its CLI runs: `Running` until the CLI
/// reports what it does (hooks, `notify`, output activity), then one of the other three.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionStatus {
    /// Its terminal is being started.
    Starting,
    /// Its CLI runs in its terminal; what its agent does is not known yet.
    Running,
    /// Its agent is working on a turn.
    Working,
    /// Its agent needs the user.
    Waiting { reason: WaitReason },
    /// Its agent finished its turn and waits for the next prompt.
    Idle,
    /// Its CLI ended with `code` (1 when it was killed by a signal).
    Exited { code: u32 },
    /// Its CLI could not be started.
    Failed { failure: LaunchFailure },
    /// Its CLI was starting or running when the app quit (or died): nothing runs it now. The
    /// session is still open (the user did not close it), so it can be restored.
    Interrupted,
}

impl SessionStatus {
    /// Its CLI runs, whatever its agent is doing: running, working, waiting or idle.
    pub fn is_running(&self) -> bool {
        matches!(
            self,
            Self::Running | Self::Working | Self::Waiting { .. } | Self::Idle
        )
    }

    /// Its CLI is starting or runs: quitting the app interrupts it.
    pub fn is_live(&self) -> bool {
        matches!(self, Self::Starting) || self.is_running()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_status() -> [SessionStatus; 8] {
        [
            SessionStatus::Starting,
            SessionStatus::Running,
            SessionStatus::Working,
            SessionStatus::Waiting {
                reason: WaitReason::Question,
            },
            SessionStatus::Idle,
            SessionStatus::Exited { code: 0 },
            SessionStatus::Failed {
                failure: LaunchFailure::spawn_failed("no pty"),
            },
            SessionStatus::Interrupted,
        ]
    }

    #[test]
    fn its_cli_runs_while_running_working_waiting_or_idle() {
        let running: Vec<bool> = every_status()
            .iter()
            .map(SessionStatus::is_running)
            .collect();
        assert_eq!(
            running,
            [false, true, true, true, true, false, false, false]
        );
    }

    #[test]
    fn it_is_live_while_starting_or_running() {
        let live: Vec<bool> = every_status().iter().map(SessionStatus::is_live).collect();
        assert_eq!(live, [true, true, true, true, true, false, false, false]);
    }
}
