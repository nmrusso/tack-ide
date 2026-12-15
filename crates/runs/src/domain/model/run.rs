use std::path::{Path, PathBuf};

use projects::ProjectId;
use shared::{Id, Timestamp};

use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::types::run_error::RunError;
use crate::domain::types::run_owner::RunOwner;
use crate::domain::types::run_placement::RunPlacement;
use crate::domain::types::run_status::RunStatus;
use crate::domain::types::terminal_ref::TerminalRef;

pub type RunId = Id<Run>;

/// A configuration running in a worktree, in its own plain terminal. One per configuration and
/// worktree; it keeps its id, port and owner across restarts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    id: RunId,
    project_id: ProjectId,
    configuration: RunConfigurationKey,
    name: String,
    worktree: PathBuf,
    owner: RunOwner,
    terminal: Option<TerminalRef>,
    port: Option<u16>,
    url: Option<String>,
    status: RunStatus,
    started_at: Timestamp,
    ended_at: Option<Timestamp>,
}

impl Run {
    /// A run whose terminal started.
    pub fn started(
        id: RunId,
        configuration: &RunConfiguration,
        placement: RunPlacement,
        terminal: TerminalRef,
    ) -> Self {
        Self {
            id,
            project_id: configuration.project_id(),
            configuration: configuration.key().clone(),
            name: configuration.name().to_owned(),
            worktree: placement.worktree,
            owner: placement.owner,
            terminal: Some(terminal),
            port: placement.port,
            url: None,
            status: RunStatus::Running,
            started_at: placement.at,
            ended_at: None,
        }
    }

    /// A run whose terminal could not be started.
    pub fn failed_to_start(
        id: RunId,
        configuration: &RunConfiguration,
        placement: RunPlacement,
        message: String,
    ) -> Self {
        Self {
            id,
            project_id: configuration.project_id(),
            configuration: configuration.key().clone(),
            name: configuration.name().to_owned(),
            worktree: placement.worktree,
            owner: placement.owner,
            terminal: None,
            port: placement.port,
            url: None,
            status: RunStatus::Failed { message },
            started_at: placement.at,
            ended_at: Some(placement.at),
        }
    }

    /// Runs again in a new terminal (restart, or start after it ended): running, no URL yet.
    /// The owner is the one who starts it now.
    pub fn relaunched(&mut self, terminal: TerminalRef, placement: RunPlacement) {
        self.terminal = Some(terminal);
        self.owner = placement.owner;
        self.port = placement.port;
        self.url = None;
        self.status = RunStatus::Running;
        self.started_at = placement.at;
        self.ended_at = None;
    }

    /// Its new terminal could not be started.
    pub fn relaunch_failed(&mut self, placement: RunPlacement, message: String) {
        self.terminal = None;
        self.owner = placement.owner;
        self.port = placement.port;
        self.url = None;
        self.status = RunStatus::Failed { message };
        self.started_at = placement.at;
        self.ended_at = Some(placement.at);
    }

    /// Asked to stop. Only a live run stops; asking again changes nothing; a restarting one
    /// refuses (`Restarting`). Its terminal, whose process the caller ends.
    pub fn stop(&mut self) -> Result<Option<TerminalRef>, RunError> {
        match self.status {
            RunStatus::Running => {
                self.status = RunStatus::Stopping;
                Ok(self.terminal.clone())
            }
            RunStatus::Stopping => Ok(self.terminal.clone()),
            RunStatus::Restarting => Err(self.restarting_error()),
            _ => Err(RunError::NotRunning(self.id)),
        }
    }

    /// Begins a restart (`Restarting` until `relaunched` or `relaunch_failed`); refused while
    /// one is in flight. Its terminal stays the old one, whose process the caller ends: the
    /// one returned, when it was still live.
    pub fn begin_restart(&mut self) -> Result<Option<TerminalRef>, RunError> {
        if self.is_restarting() {
            return Err(self.restarting_error());
        }
        let to_end = self.is_live().then(|| self.terminal.clone()).flatten();
        self.status = RunStatus::Restarting;
        Ok(to_end)
    }

    /// The refusal of anything that would race a restart in flight.
    pub fn restarting_error(&self) -> RunError {
        RunError::Restarting(self.name.clone())
    }

    /// Its terminal `terminal` ended with `code`. Only its current terminal counts (a restart
    /// leaves the old one behind), and not while it restarts (that exit is the restart's own);
    /// a stopped run is `Stopped`, else `Exited`. Whether it changed.
    pub fn record_exit(&mut self, terminal: &TerminalRef, code: u32, at: Timestamp) -> bool {
        if self.terminal.as_ref() != Some(terminal) || !self.is_live() || self.is_restarting() {
            return false;
        }
        self.status = if self.is_stopping() {
            RunStatus::Stopped
        } else {
            RunStatus::Exited { code }
        };
        self.ended_at = Some(at);
        true
    }

    /// The URL its output announced. The first one wins, while it runs (not while it restarts:
    /// the old process's output no longer counts). Whether it changed.
    pub fn found_url(&mut self, url: String) -> bool {
        if self.url.is_some() || !self.is_live() || self.is_restarting() {
            return false;
        }
        self.url = Some(url);
        true
    }

    /// Whether it is configuration `key` in `worktree`.
    pub fn runs(&self, key: &RunConfigurationKey, worktree: &Path) -> bool {
        &self.configuration == key && self.worktree == worktree
    }

    /// Its process runs, is being stopped or restarted: it holds its terminal and port.
    pub fn is_live(&self) -> bool {
        matches!(
            self.status,
            RunStatus::Running | RunStatus::Stopping | RunStatus::Restarting
        )
    }

    /// Its process runs and nobody asked it to stop or restart.
    pub fn is_running(&self) -> bool {
        matches!(self.status, RunStatus::Running)
    }

    pub fn is_stopping(&self) -> bool {
        matches!(self.status, RunStatus::Stopping)
    }

    /// A restart of it is in flight.
    pub fn is_restarting(&self) -> bool {
        matches!(self.status, RunStatus::Restarting)
    }

    /// A restart is in flight that began when `terminal` was its terminal (nothing else
    /// relaunched it since).
    pub fn is_restarting_from(&self, terminal: Option<&TerminalRef>) -> bool {
        self.is_restarting() && self.terminal.as_ref() == terminal
    }

    pub fn has_ended(&self) -> bool {
        !self.is_live()
    }

    pub fn id(&self) -> RunId {
        self.id
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    pub fn configuration(&self) -> &RunConfigurationKey {
        &self.configuration
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn worktree(&self) -> &Path {
        &self.worktree
    }

    pub fn owner(&self) -> &RunOwner {
        &self.owner
    }

    pub fn terminal(&self) -> Option<&TerminalRef> {
        self.terminal.as_ref()
    }

    pub fn port(&self) -> Option<u16> {
        self.port
    }

    pub fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    pub fn status(&self) -> &RunStatus {
        &self.status
    }

    pub fn started_at(&self) -> Timestamp {
        self.started_at
    }

    pub fn ended_at(&self) -> Option<Timestamp> {
        self.ended_at
    }
}

#[cfg(test)]
mod tests {
    use sessions::SessionId;

    use super::*;
    use crate::domain::types::run_configuration_draft::RunConfigurationDraft;
    use crate::domain::types::run_origin::RunOrigin;

    fn configuration() -> RunConfiguration {
        RunConfiguration::new(
            ProjectId::new(),
            RunConfigurationKey::parse("package:dev").unwrap(),
            RunOrigin::UserDefined,
            RunConfigurationDraft {
                name: "dev".to_owned(),
                command: "pnpm dev".to_owned(),
                ..RunConfigurationDraft::default()
            },
        )
        .unwrap()
    }

    fn placement(at: i64) -> RunPlacement {
        RunPlacement {
            worktree: PathBuf::from("/work/app"),
            owner: RunOwner {
                session_id: SessionId::new(),
                subagent_id: None,
            },
            port: Some(3000),
            at: Timestamp::from_millis(at),
        }
    }

    fn run() -> Run {
        Run::started(
            RunId::new(),
            &configuration(),
            placement(10),
            TerminalRef::new("t1"),
        )
    }

    #[test]
    fn a_started_run_is_live_for_its_configuration_and_worktree() {
        let run = run();
        assert!(run.is_live());
        assert!(run.runs(
            &RunConfigurationKey::parse("package:dev").unwrap(),
            Path::new("/work/app")
        ));
        assert!(!run.runs(
            &RunConfigurationKey::parse("package:dev").unwrap(),
            Path::new("/work/other")
        ));
        assert_eq!(run.port(), Some(3000));
    }

    #[test]
    fn its_exit_ends_it_with_the_code() {
        let mut run = run();
        assert!(run.record_exit(&TerminalRef::new("t1"), 2, Timestamp::from_millis(20)));
        assert_eq!(run.status(), &RunStatus::Exited { code: 2 });
        assert_eq!(run.ended_at(), Some(Timestamp::from_millis(20)));
        assert!(run.has_ended());
        assert!(!run.record_exit(&TerminalRef::new("t1"), 0, Timestamp::from_millis(30)));
    }

    #[test]
    fn a_stopped_run_ends_stopped() {
        let mut run = run();
        assert_eq!(run.stop().unwrap(), Some(TerminalRef::new("t1")));
        assert_eq!(
            run.stop().unwrap(),
            Some(TerminalRef::new("t1")),
            "asked again, its process is ended again"
        );
        assert!(run.is_stopping() && run.is_live());
        assert!(run.record_exit(&TerminalRef::new("t1"), 1, Timestamp::from_millis(20)));
        assert_eq!(run.status(), &RunStatus::Stopped);
        let run_id = run.id();
        assert!(matches!(run.stop(), Err(RunError::NotRunning(id)) if id == run_id));
    }

    #[test]
    fn only_its_current_terminal_counts() {
        let mut run = run();
        run.stop().unwrap();
        run.relaunched(TerminalRef::new("t2"), placement(15));
        assert!(!run.record_exit(&TerminalRef::new("t1"), 1, Timestamp::from_millis(20)));
        assert!(run.is_live());
        assert_eq!(run.started_at(), Timestamp::from_millis(15));
        assert!(run.record_exit(&TerminalRef::new("t2"), 0, Timestamp::from_millis(25)));
    }

    #[test]
    fn the_first_url_wins_while_it_runs() {
        let mut run = run();
        assert!(run.found_url("http://localhost:3000/".to_owned()));
        assert!(!run.found_url("http://localhost:3001/".to_owned()));
        assert_eq!(run.url(), Some("http://localhost:3000/"));
        run.relaunched(TerminalRef::new("t2"), placement(15));
        assert_eq!(run.url(), None, "a new process announces its URL again");
        run.record_exit(&TerminalRef::new("t2"), 0, Timestamp::from_millis(20));
        assert!(!run.found_url("http://localhost:3000/".to_owned()));
    }

    #[test]
    fn a_run_that_could_not_start_has_failed() {
        let run = Run::failed_to_start(
            RunId::new(),
            &configuration(),
            placement(10),
            "no shell".to_owned(),
        );
        assert!(run.has_ended());
        assert_eq!(run.terminal(), None);
        assert_eq!(
            run.status(),
            &RunStatus::Failed {
                message: "no shell".to_owned()
            }
        );
    }

    #[test]
    fn a_restart_holds_the_run_until_it_relaunches() {
        let mut run = run();

        let to_kill = run.begin_restart().unwrap();

        assert_eq!(to_kill, Some(TerminalRef::new("t1")));
        assert!(run.is_restarting() && run.is_live() && !run.is_running());
        assert!(run.is_restarting_from(Some(&TerminalRef::new("t1"))));
        assert!(!run.is_restarting_from(Some(&TerminalRef::new("t2"))));
        assert!(matches!(
            run.begin_restart(),
            Err(RunError::Restarting(name)) if name == "dev"
        ));
        assert!(matches!(run.stop(), Err(RunError::Restarting(name)) if name == "dev"));
        assert!(
            !run.record_exit(&TerminalRef::new("t1"), 1, Timestamp::from_millis(20)),
            "the old process's exit is the restart's own doing"
        );
        assert!(!run.found_url("http://localhost:3000/".to_owned()));
        run.relaunched(TerminalRef::new("t2"), placement(30));
        assert!(run.is_running() && !run.is_restarting());
    }

    #[test]
    fn an_ended_run_restarts_with_nothing_to_kill() {
        let mut run = run();
        run.record_exit(&TerminalRef::new("t1"), 0, Timestamp::from_millis(20));

        assert!(matches!(run.begin_restart(), Ok(None)));
        assert!(run.is_restarting_from(Some(&TerminalRef::new("t1"))));
        run.relaunch_failed(placement(30), "no port".to_owned());
        assert!(run.has_ended() && !run.is_restarting());
    }
}
