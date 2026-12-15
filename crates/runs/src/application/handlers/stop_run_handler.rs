use crate::application::commands::stop_run_command::StopRunCommand;
use crate::application::mappers::run_view::RunView;
use crate::application::services::run_launcher::RunLauncher;
use crate::application::services::run_registry::RunRegistry;
use crate::application::validations::ids::run_id;
use crate::domain::model::run::Run;
use crate::domain::types::run_error::RunError;

/// Stops a live run: its whole process group gets the hang-up (a forced kill after a grace
/// period); it is `stopping` until its exit arrives, then `stopped`.
#[derive(Clone)]
pub struct StopRunHandler {
    registry: RunRegistry,
    launcher: RunLauncher,
}

impl StopRunHandler {
    pub(crate) fn new(registry: RunRegistry, launcher: RunLauncher) -> Self {
        Self { registry, launcher }
    }

    pub fn handle(&self, command: StopRunCommand) -> Result<RunView, RunError> {
        let run_id = run_id(&command.run_id)?;
        self.registry.change(|tx| {
            let mut run = tx.find(run_id)?;
            self.launcher.stop(&mut run, Run::stop)?;
            tracing::info!(%run_id, "run stopping");
            let view = RunView::from(&run);
            tx.save(run);
            Ok(view)
        })
    }
}
