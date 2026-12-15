use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::ports::terminal_output::TerminalOutput;
use crate::application::services::counting_terminal_output::CountingTerminalOutput;
use crate::application::services::output_count::OutputCount;
use crate::domain::model::terminal::TerminalId;

/// How many bytes each terminal has printed, counted on its way to the terminal's output. Only
/// sizes: the content is never looked at. A count lives as long as the terminal's record: it is
/// forgotten when the process exits.
#[derive(Default)]
pub(crate) struct TerminalOutputCounters {
    counters: Mutex<HashMap<TerminalId, Arc<OutputCount>>>,
}

impl TerminalOutputCounters {
    /// Starts counting `terminal_id`'s output: what to hand to the PTY host instead of `output`.
    pub(crate) fn count(
        &self,
        terminal_id: TerminalId,
        output: Arc<dyn TerminalOutput>,
    ) -> Arc<dyn TerminalOutput> {
        let counter = Arc::new(OutputCount::default());
        self.counters
            .lock_unpoisoned()
            .insert(terminal_id, counter.clone());
        Arc::new(CountingTerminalOutput::new(counter, output))
    }

    /// Stops counting (its process never started, or it exited).
    pub(crate) fn forget(&self, terminal_id: TerminalId) {
        self.counters.lock_unpoisoned().remove(&terminal_id);
    }

    /// The bytes `terminal_id` printed so far (a few more when its output had to wait, see
    /// `OutputCount`); `None` when it is not counted.
    pub(crate) fn bytes(&self, terminal_id: TerminalId) -> Option<u64> {
        self.counters
            .lock_unpoisoned()
            .get(&terminal_id)
            .map(|counter| counter.look())
    }
}
