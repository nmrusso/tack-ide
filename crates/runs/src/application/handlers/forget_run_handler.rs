use crate::application::commands::forget_run_command::ForgetRunCommand;
use crate::application::services::run_outputs::RunOutputs;
use crate::application::services::run_registry::RunRegistry;
use crate::application::validations::ids::run_id;
use crate::domain::types::run_error::RunError;

/// Drops an ended run and its kept output; a live one is stopped first (`StillRunning`).
#[derive(Clone)]
pub struct ForgetRunHandler {
    registry: RunRegistry,
    outputs: RunOutputs,
}

impl ForgetRunHandler {
    pub(crate) fn new(registry: RunRegistry, outputs: RunOutputs) -> Self {
        Self { registry, outputs }
    }

    pub fn handle(&self, command: ForgetRunCommand) -> Result<(), RunError> {
        let run_id = run_id(&command.run_id)?;
        self.registry.change(|tx| {
            if tx.find(run_id)?.is_live() {
                return Err(RunError::StillRunning(run_id));
            }
            tx.remove(run_id);
            self.outputs.forget(run_id);
            Ok(())
        })
    }
}
