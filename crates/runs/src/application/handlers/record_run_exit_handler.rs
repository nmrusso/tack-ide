use std::sync::Arc;

use shared::Clock;

use crate::application::commands::record_run_exit_command::RecordRunExitCommand;
use crate::application::services::run_registry::RunRegistry;

/// A terminal ended: the run whose current terminal it is ends (`stopped` when it was asked
/// to stop, else `exited` with the code). Whether a run changed (any other terminal is not a
/// run's). Any terminal's exit wakes a restart waiting for its old process's port.
#[derive(Clone)]
pub struct RecordRunExitHandler {
    registry: RunRegistry,
    clock: Arc<dyn Clock>,
}

impl RecordRunExitHandler {
    pub(crate) fn new(registry: RunRegistry, clock: Arc<dyn Clock>) -> Self {
        Self { registry, clock }
    }

    pub fn handle(&self, command: RecordRunExitCommand) -> bool {
        let at = self.clock.now();
        let changed = self.registry.change(|tx| {
            let Some(mut run) = tx.find_by_terminal(&command.terminal) else {
                return false;
            };
            if !run.record_exit(&command.terminal, command.exit_code, at) {
                return false;
            }
            tracing::info!(run_id = %run.id(), exit_code = command.exit_code, "run ended");
            tx.save(run);
            true
        });
        self.registry.terminal_exited();
        changed
    }
}
