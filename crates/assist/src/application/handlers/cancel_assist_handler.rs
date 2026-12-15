use crate::application::commands::cancel_assist_command::CancelAssistCommand;
use crate::application::services::assist_runs::AssistRuns;
use crate::domain::model::assist_request::AssistRequestId;
use crate::domain::types::assist_error::AssistError;

/// Asks a running request to stop: its CLI is killed and it ends with a `cancelled` failure. A
/// request that already ended (or is unknown) is left alone.
#[derive(Clone)]
pub struct CancelAssistHandler {
    runs: AssistRuns,
}

impl CancelAssistHandler {
    pub(crate) fn new(runs: AssistRuns) -> Self {
        Self { runs }
    }

    pub fn handle(&self, command: CancelAssistCommand) -> Result<(), AssistError> {
        let id = AssistRequestId::parse(&command.request_id)
            .map_err(|error| AssistError::invalid_input("requestId", error.to_string()))?;
        if self.runs.cancel(&id) {
            tracing::info!(request = %id, "assist request cancelled");
        }
        Ok(())
    }
}
