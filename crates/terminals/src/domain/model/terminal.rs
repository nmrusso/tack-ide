use shared::Id;

use crate::domain::events::terminal_exited::TerminalExited;
use crate::domain::model::terminal_size::TerminalSize;
use crate::domain::model::working_directory::WorkingDirectory;
use crate::domain::types::terminal_error::TerminalError;
use crate::domain::types::terminal_launch::TerminalLaunch;
use crate::domain::types::terminal_status::TerminalStatus;
use shared::SessionId;

pub type TerminalId = Id<Terminal>;

/// A process running in a PTY, owned by a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Terminal {
    id: TerminalId,
    session_id: SessionId,
    cwd: WorkingDirectory,
    launch: TerminalLaunch,
    size: TerminalSize,
    status: TerminalStatus,
}

impl Terminal {
    /// A terminal whose process was just started: `Running`, at its initial `size`.
    pub(crate) fn started(
        id: TerminalId,
        session_id: SessionId,
        cwd: WorkingDirectory,
        launch: TerminalLaunch,
        size: TerminalSize,
    ) -> Self {
        Self {
            id,
            session_id,
            cwd,
            launch,
            size,
            status: TerminalStatus::Running,
        }
    }

    pub fn id(&self) -> TerminalId {
        self.id
    }

    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    pub fn cwd(&self) -> &WorkingDirectory {
        &self.cwd
    }

    pub fn launch(&self) -> &TerminalLaunch {
        &self.launch
    }

    /// The size the terminal was started with (the live size lives in the PTY).
    pub fn size(&self) -> TerminalSize {
        self.size
    }

    pub fn status(&self) -> TerminalStatus {
        self.status
    }

    pub fn is_running(&self) -> bool {
        matches!(self.status, TerminalStatus::Running)
    }

    pub fn has_exited(&self) -> bool {
        !self.is_running()
    }

    pub fn exit_code(&self) -> Option<u32> {
        match self.status {
            TerminalStatus::Exited { code } => Some(code),
            TerminalStatus::Running => None,
        }
    }

    /// Input reaches the process only while it runs.
    pub(crate) fn ensure_accepts_input(&self) -> Result<(), TerminalError> {
        self.ensure_running()
    }

    /// Only a running process can be told about a new size.
    pub(crate) fn ensure_resizable(&self) -> Result<(), TerminalError> {
        self.ensure_running()
    }

    /// Records the end of the process. The first exit wins: a terminal that already exited
    /// keeps its code and yields no event.
    pub(crate) fn mark_exited(&mut self, exit_code: u32) -> Option<TerminalExited> {
        if self.has_exited() {
            return None;
        }
        self.status = TerminalStatus::Exited { code: exit_code };
        Some(TerminalExited {
            terminal_id: self.id,
            session_id: self.session_id,
            exit_code,
        })
    }

    fn ensure_running(&self) -> Result<(), TerminalError> {
        if self.is_running() {
            Ok(())
        } else {
            Err(TerminalError::NotRunning(self.id))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terminal() -> Terminal {
        Terminal::started(
            TerminalId::new(),
            SessionId::new(),
            WorkingDirectory::new("/tmp").expect("absolute"),
            TerminalLaunch::DefaultShell,
            TerminalSize::new(80, 24).expect("valid size"),
        )
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn a_started_terminal_is_running() {
        let terminal = terminal();
        assert!(terminal.is_running());
        assert!(!terminal.has_exited());
        assert_eq!(terminal.exit_code(), None);
        assert!(terminal.ensure_accepts_input().is_ok());
        assert!(terminal.ensure_resizable().is_ok());
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn marking_it_exited_records_the_code_and_yields_the_event() {
        let mut terminal = terminal();
        let event = terminal.mark_exited(3);
        assert_eq!(
            event,
            Some(TerminalExited {
                terminal_id: terminal.id(),
                session_id: terminal.session_id(),
                exit_code: 3,
            })
        );
        assert!(terminal.has_exited());
        assert_eq!(terminal.exit_code(), Some(3));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn the_first_exit_wins() {
        let mut terminal = terminal();
        terminal.mark_exited(0);
        assert_eq!(terminal.mark_exited(9), None);
        assert_eq!(terminal.exit_code(), Some(0));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn an_exited_terminal_takes_no_input_and_no_resize() {
        let mut terminal = terminal();
        terminal.mark_exited(0);
        let not_running = Err(TerminalError::NotRunning(terminal.id()));
        assert_eq!(terminal.ensure_accepts_input(), not_running);
        assert_eq!(terminal.ensure_resizable(), not_running);
    }
}
