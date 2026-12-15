use std::sync::Arc;

use terminals::TerminalOutput;

use crate::application::ports::session_output::SessionOutput;

/// Hands a terminal's output (Terminal module port) to the session's output.
pub(crate) struct SessionOutputBridge {
    output: Arc<dyn SessionOutput>,
}

impl SessionOutputBridge {
    pub(crate) fn new(output: Arc<dyn SessionOutput>) -> Self {
        Self { output }
    }
}

impl TerminalOutput for SessionOutputBridge {
    fn send(&self, chunk: Vec<u8>) {
        self.output.send(chunk);
    }

    fn process_ended(&self) {
        self.output.process_ended();
    }
}
