use std::sync::Arc;

use crate::application::commands::attach_run_output_command::AttachRunOutputCommand;
use crate::application::ports::run_output::RunOutput;
use crate::application::services::run_outputs::RunOutputs;
use crate::application::services::run_registry::RunRegistry;
use crate::application::validations::ids::run_id;
use crate::domain::types::run_error::RunError;

/// Streams a run's output to `output`: its recent output at once, then live.
#[derive(Clone)]
pub struct AttachRunOutputHandler {
    registry: RunRegistry,
    outputs: RunOutputs,
}

impl AttachRunOutputHandler {
    pub(crate) fn new(registry: RunRegistry, outputs: RunOutputs) -> Self {
        Self { registry, outputs }
    }

    pub fn handle(
        &self,
        command: AttachRunOutputCommand,
        output: Arc<dyn RunOutput>,
    ) -> Result<(), RunError> {
        let run_id = run_id(&command.run_id)?;
        self.registry.read(|tx| tx.find(run_id))?;
        // A run that never started has no output: nothing to stream.
        self.outputs.attach(run_id, output);
        Ok(())
    }
}
