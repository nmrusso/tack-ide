use crate::application::commands::stop_all_runs_command::StopAllRunsCommand;
use crate::application::services::run_launcher::RunLauncher;
use crate::application::services::run_registry::RunRegistry;
use crate::application::validations::ids::project_id;
use crate::domain::model::run::Run;
use crate::domain::types::run_error::RunError;

/// Stops every running run (of one project, when given); a stopping or restarting one is left
/// alone. How many were asked to stop.
#[derive(Clone)]
pub struct StopAllRunsHandler {
    registry: RunRegistry,
    launcher: RunLauncher,
}

impl StopAllRunsHandler {
    pub(crate) fn new(registry: RunRegistry, launcher: RunLauncher) -> Self {
        Self { registry, launcher }
    }

    pub fn handle(&self, command: StopAllRunsCommand) -> Result<u32, RunError> {
        let project = command.project_id.as_deref().map(project_id).transpose()?;
        self.registry.change(|tx| {
            let mut stopped = 0;
            for mut run in tx.list() {
                let in_scope = project.is_none_or(|project| run.project_id() == project);
                if !in_scope || !run.is_running() {
                    continue;
                }
                self.launcher.stop(&mut run, Run::stop)?;
                tx.save(run);
                stopped += 1;
            }
            tracing::info!(stopped, "runs stopping");
            Ok(stopped)
        })
    }
}
