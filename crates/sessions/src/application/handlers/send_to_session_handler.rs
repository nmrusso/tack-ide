use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::application::commands::send_to_session_command::SendToSessionCommand;
use crate::application::ports::session_terminals::SessionTerminals;
use crate::application::services::session_changes::SessionChanges;
use crate::domain::types::input_delivery::InputDelivery;
use crate::domain::types::pasted_text::PastedText;
use crate::domain::types::session_error::SessionError;

/// Writes a message to a session's CLI as a bracketed paste (a multi-line message arrives
/// whole) and, when asked, submits it with Enter after `submit_pause` (so the CLI has read the
/// paste as one before the key comes). A working agent's CLI queues it; a session whose CLI does
/// not run, or whose agent waits for an answer to its own prompt, refuses it. A message with
/// nothing left once cleaned writes nothing (not even the Enter).
///
/// Blocking (writes to the terminal, pauses before submitting): `Clone` for async entry points.
#[derive(Clone)]
pub struct SendToSessionHandler {
    changes: SessionChanges,
    terminals: Arc<dyn SessionTerminals>,
    submit_pause: Duration,
}

impl SendToSessionHandler {
    pub(crate) fn new(
        changes: SessionChanges,
        terminals: Arc<dyn SessionTerminals>,
        submit_pause: Duration,
    ) -> Self {
        Self {
            changes,
            terminals,
            submit_pause,
        }
    }

    pub fn handle(&self, command: SendToSessionCommand) -> Result<InputDelivery, SessionError> {
        let (terminal, delivery) = {
            let _reading = self.changes.lock();
            self.changes.find(command.session_id)?.input_delivery()?
        };
        let pasted = PastedText::new(&command.text);
        if pasted.is_empty() {
            // An Enter alone would submit whatever the user left in the prompt.
            return Ok(delivery);
        }
        self.terminals.write(&terminal, &pasted.bracketed())?;
        if command.submit {
            thread::sleep(self.submit_pause);
            self.terminals.write(&terminal, PastedText::SUBMIT)?;
        }
        tracing::info!(
            session_id = %command.session_id,
            ?delivery,
            chars = pasted.text().chars().count(),
            submitted = command.submit,
            "message sent to the session"
        );
        Ok(delivery)
    }
}
