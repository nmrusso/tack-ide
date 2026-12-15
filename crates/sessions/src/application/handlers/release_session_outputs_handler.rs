use crate::application::commands::release_session_outputs_command::ReleaseSessionOutputsCommand;
use crate::application::services::session_outputs::SessionOutputs;

/// Releases the output of every session launched so far whose terminal still writes to it
/// (`SessionOutput::release`): their output is dropped from then on instead of going to a UI
/// that no longer exists, until the new one attaches (`AttachSessionOutput`). The CLIs keep
/// running. Returns how many it released.
#[derive(Clone)]
pub struct ReleaseSessionOutputsHandler {
    outputs: SessionOutputs,
}

impl ReleaseSessionOutputsHandler {
    pub(crate) fn new(outputs: SessionOutputs) -> Self {
        Self { outputs }
    }

    pub fn handle(&self, _command: ReleaseSessionOutputsCommand) -> usize {
        let released = self.outputs.release_all();
        tracing::info!(released, "session outputs released");
        released
    }
}
