use crate::application::commands::cancel_all_assists_command::CancelAllAssistsCommand;
use crate::application::services::assist_runs::AssistRuns;

/// Asks every running request to stop and waits (up to the command's bound) until their runs
/// ended — their CLIs' process groups killed; returns how many were running. Blocking.
#[derive(Clone)]
pub struct CancelAllAssistsHandler {
    runs: AssistRuns,
}

impl CancelAllAssistsHandler {
    pub(crate) fn new(runs: AssistRuns) -> Self {
        Self { runs }
    }

    pub fn handle(&self, command: CancelAllAssistsCommand) -> usize {
        let cancelled = self.runs.cancel_all();
        if cancelled > 0 && !self.runs.wait_until_none_running(command.wait_for_end) {
            tracing::warn!(
                cancelled,
                "assist requests still ending after their cancellation"
            );
        }
        cancelled
    }
}
