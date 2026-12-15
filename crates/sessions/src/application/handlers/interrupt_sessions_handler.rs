use crate::application::commands::interrupt_sessions_command::InterruptSessionsCommand;
use crate::application::services::session_changes::SessionChanges;

/// The app is quitting: every open session whose CLI is starting or running becomes
/// `Interrupted` and is saved so, before its terminal is killed (that terminal's exit then
/// changes nothing). Sessions stay open: the next start offers to restore them. A session that
/// cannot be saved is logged and left as it was. Returns how many were interrupted.
#[derive(Clone)]
pub struct InterruptSessionsHandler {
    changes: SessionChanges,
}

impl InterruptSessionsHandler {
    pub(crate) fn new(changes: SessionChanges) -> Self {
        Self { changes }
    }

    pub fn handle(&self, _command: InterruptSessionsCommand) -> usize {
        let _changing = self.changes.lock();
        let now = self.changes.now();
        let mut interrupted = 0;
        for mut session in self.changes.open_sessions() {
            let Some(changed) = session.interrupt(now) else {
                continue;
            };
            let id = session.id();
            match self.changes.save(session) {
                Ok(()) => {
                    self.changes.publish(changed);
                    interrupted += 1;
                }
                Err(error) => {
                    tracing::warn!(session_id = %id, error = %shared::error_chain(&error), "cannot save a session interrupted by the quit");
                }
            }
        }
        interrupted
    }
}
