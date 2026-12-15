use std::path::Path;
use std::sync::Arc;

use shared::Clock;

use crate::application::commands::start_run_command::StartRunCommand;
use crate::application::mappers::run_view::RunView;
use crate::application::services::run_configurations::RunConfigurations;
use crate::application::services::run_launcher::RunLauncher;
use crate::application::services::run_registry::RunRegistry;
use crate::application::validations::ids::{agent_id, project_id, session_id};
use crate::application::validations::worktree_path::worktree_path;
use crate::domain::model::run::{Run, RunId};
use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::types::run_error::RunError;
use crate::domain::types::run_owner::RunOwner;
use crate::domain::types::run_placement::RunPlacement;

/// Starts a configuration in a worktree, in a new plain terminal of the context's session. One
/// run per configuration and worktree: a live one refuses (`AlreadyRunning`, or `Restarting`
/// while a restart of it is in flight); an ended one runs again (same id, its port when free).
/// The port is chosen (and waited for) before the registry transaction and confirmed in it. A
/// process that cannot start leaves the run `failed` (returned, not an error). Blocking (reads
/// files, may wait for the port, spawns).
#[derive(Clone)]
pub struct StartRunHandler {
    configurations: RunConfigurations,
    registry: RunRegistry,
    launcher: RunLauncher,
    clock: Arc<dyn Clock>,
}

impl StartRunHandler {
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

    pub fn handle(&self, command: StartRunCommand) -> Result<RunView, RunError> {
        let project_id = project_id(&command.project_id)?;
        let session_id = session_id(&command.session_id)?;
        let subagent_id = command.subagent_id.as_deref().map(agent_id).transpose()?;
        let worktree = worktree_path(&command.worktree)?;
        let key = RunConfigurationKey::parse(&command.configuration_key)?;
        let configuration = self
            .configurations
            .find(project_id, &key, Some(&worktree))?;

        let existing = self
            .registry
            .read(|tx| tx.find_by_configuration(&key, &worktree));
        refuse_live(existing.as_ref(), &configuration, &worktree)?;
        let run_id = existing.as_ref().map_or_else(RunId::new, Run::id);
        let chosen = self.launcher.choose_port(
            run_id,
            &configuration,
            existing.as_ref().and_then(Run::port),
        )?;

        self.registry.change(|tx| {
            let existing = tx.find_by_configuration(&key, &worktree);
            refuse_live(existing.as_ref(), &configuration, &worktree)?;
            let run_id = existing.as_ref().map_or(run_id, Run::id);
            let port = self
                .launcher
                .confirm_port(tx, run_id, &configuration, chosen)?;
            let placement = RunPlacement {
                worktree: worktree.clone(),
                owner: RunOwner {
                    session_id,
                    subagent_id,
                },
                port,
                at: self.clock.now(),
            };
            let size = (command.cols, command.rows);
            let run = match existing {
                None => self.launcher.start(&configuration, run_id, placement, size),
                Some(mut run) => {
                    self.launcher
                        .relaunch(&configuration, &mut run, placement, size);
                    run
                }
            };
            tracing::info!(
                %run_id,
                key = %configuration.key(),
                worktree = %worktree.display(),
                ?port,
                live = run.is_live(),
                "run started"
            );
            let view = RunView::from(&run);
            tx.save(run);
            Ok(view)
        })
    }
}

/// Refuses to start `configuration` in `worktree` while its run there is live.
fn refuse_live(
    existing: Option<&Run>,
    configuration: &RunConfiguration,
    worktree: &Path,
) -> Result<(), RunError> {
    match existing {
        Some(run) if run.is_restarting() => Err(run.restarting_error()),
        Some(run) if run.is_live() => Err(RunError::AlreadyRunning {
            name: configuration.name().to_owned(),
            worktree: worktree.display().to_string(),
        }),
        _ => Ok(()),
    }
}
