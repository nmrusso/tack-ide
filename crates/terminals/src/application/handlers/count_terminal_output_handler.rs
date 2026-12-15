use std::sync::Arc;

use crate::application::queries::count_terminal_output_query::CountTerminalOutputQuery;
use crate::application::services::terminal_output_counters::TerminalOutputCounters;
use crate::domain::model::terminal::TerminalId;
use crate::domain::types::terminal_error::TerminalError;

/// The bytes a terminal's process has printed so far (0 for one that printed nothing yet).
/// Every spawned terminal is counted until it exits, so an uncounted one is not found.
/// Cheap: other modules may poll it.
#[derive(Clone)]
pub struct CountTerminalOutputHandler {
    counters: Arc<TerminalOutputCounters>,
}

impl CountTerminalOutputHandler {
    pub(crate) fn new(counters: Arc<TerminalOutputCounters>) -> Self {
        Self { counters }
    }

    pub fn handle(&self, query: CountTerminalOutputQuery) -> Result<u64, TerminalError> {
        let id = TerminalId::parse(&query.terminal_id)
            .map_err(|_| TerminalError::InvalidId(query.terminal_id.clone()))?;
        self.counters.bytes(id).ok_or(TerminalError::NotFound(id))
    }
}
