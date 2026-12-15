use std::sync::Arc;

use crate::application::commands::attach_session_output_command::AttachSessionOutputCommand;
use crate::application::ports::session_output::SessionOutput;
use crate::application::services::session_changes::SessionChanges;
use crate::application::services::session_outputs::SessionOutputs;
use crate::application::validations::ids::session_id;
use crate::domain::types::session_error::SessionError;

/// Streams a running session's output to `output`: its recent output at once, then live. For a
/// page that did not start it (the UI was reloaded).
#[derive(Clone)]
pub struct AttachSessionOutputHandler {
    changes: SessionChanges,
    outputs: SessionOutputs,
}

impl AttachSessionOutputHandler {
    pub(crate) fn new(changes: SessionChanges, outputs: SessionOutputs) -> Self {
        Self { changes, outputs }
    }

    pub fn handle(
        &self,
        command: AttachSessionOutputCommand,
        output: Arc<dyn SessionOutput>,
    ) -> Result<(), SessionError> {
        let id = session_id(&command.session_id)?;
        self.changes.find(id)?;
        // A session whose CLI does not run has no output: nothing to stream.
        self.outputs.attach(id, output);
        Ok(())
    }
}
