use std::sync::Arc;

use shared::Clock;

use crate::application::commands::restart_run_command::RestartRunCommand;
use crate::application::mappers::run_view::RunView;
use crate::application::services::run_configurations::RunConfigurations;
use crate::application::services::run_launcher::RunLauncher;
use crate::application::services::run_registry::RunRegistry;
use crate::application::validations::ids::run_id;
use crate::domain::model::run::{Run, RunId};
use crate::domain::types::run_error::RunError;
use crate::domain::types::run_placement::RunPlacement;
use crate::domain::types::terminal_ref::TerminalRef;

/// Runs a run again with its configuration as it is now, in three steps. In one registry
/// transaction it becomes `restarting` (a restart already in flight refuses: `Restarting`) and
/// its old terminal is told to end. Outside any transaction it waits (bounded) for its port to
/// be free again and keeps it, else gets another. In a second transaction, while that restart
/// is still the one in flight, a new terminal starts (same run id; the old terminal's exit
/// changes nothing), or the run ends `failed` when there is no port. Blocking (may wait for the
/// port, spawns).
#[derive(Clone)]
pub struct RestartRunHandler {
    configurations: RunConfigurations,
    registry: RunRegistry,
    launcher: RunLauncher,
    clock: Arc<dyn Clock>,
}

impl RestartRunHandler {
    pub(crate) fn new(
        configurations: RunConfigurations,
        registry: RunRegistry,
        launcher: RunLauncher,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            configurations,
            registry,
            launcher,
            clock,
        }
    }

    pub fn handle(&self, command: RestartRunCommand) -> Result<RunView, RunError> {
        let run_id = run_id(&command.run_id)?;
        let run = self.registry.read(|tx| tx.find(run_id))?;
        let configuration = self.configurations.find(
            run.project_id(),
            run.configuration(),
            Some(run.worktree()),
        )?;
        let restarting_from = self.begin(run_id)?;
        let chosen = self
            .launcher
            .choose_port(run_id, &configuration, run.port());

        self.registry.change(|tx| {
            let mut run = tx.find(run_id)?;
            if !run.is_restarting_from(restarting_from.as_ref()) {
                tracing::warn!(%run_id, "run changed during its restart: not relaunched");
                return Ok(RunView::from(&run));
            }
            let port = match chosen
                .and_then(|port| self.launcher.confirm_port(tx, run_id, &configuration, port))
            {
                Ok(port) => port,
                Err(error) => {
                    tracing::warn!(%run_id, error = %shared::error_chain(&error), "run not restarted");
                    run.relaunch_failed(
                        self.placement(&run, run.port()),
                        shared::error_chain(&error),
                    );
                    tx.save(run);
                    return Err(error);
                }
            };
            let placement = self.placement(&run, port);
            self.launcher.relaunch(
                &configuration,
                &mut run,
                placement,
                (command.cols, command.rows),
            );
            tracing::info!(%run_id, ?port, live = run.is_live(), "run restarted");
            let view = RunView::from(&run);
            tx.save(run);
            Ok(view)
        })
    }

    /// Step one, in one transaction: run `run_id` becomes `restarting` and its live terminal
    /// is told to end. The terminal it had then (the restart's mark).
    fn begin(&self, run_id: RunId) -> Result<Option<TerminalRef>, RunError> {
        self.registry.change(|tx| {
            let mut run = tx.find(run_id)?;
            self.launcher.stop(&mut run, Run::begin_restart)?;
            let restarting_from = run.terminal().cloned();
            tx.save(run);
            Ok(restarting_from)
        })
    }

    /// Where `run` runs again: same worktree and owner, on `port`, now.
    fn placement(&self, run: &Run, port: Option<u16>) -> RunPlacement {
        RunPlacement {
            worktree: run.worktree().to_path_buf(),
            owner: run.owner().clone(),
            port,
            at: self.clock.now(),
        }
    }
}
