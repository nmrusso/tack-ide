use std::sync::Arc;

use crate::application::ports::terminal_output::TerminalOutput;
use crate::application::services::output_count::OutputCount;

/// A terminal's output that counts each chunk's size before handing it on, and that it waits
/// while it does.
pub(crate) struct CountingTerminalOutput {
    count: Arc<OutputCount>,
    output: Arc<dyn TerminalOutput>,
}

impl CountingTerminalOutput {
    pub(crate) fn new(count: Arc<OutputCount>, output: Arc<dyn TerminalOutput>) -> Self {
        Self { count, output }
    }
}

impl TerminalOutput for CountingTerminalOutput {
    fn send(&self, chunk: Vec<u8>) {
        self.count.start_sending(chunk.len());
        self.output.send(chunk);
        self.count.sent();
    }

    fn process_ended(&self) {
        self.output.process_ended();
    }
}
