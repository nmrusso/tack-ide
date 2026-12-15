use std::sync::Arc;

use shared::EventBus;

use crate::application::ports::pty_exit_listener::PtyExitListener;
use crate::application::services::exited_terminals::ExitedTerminals;
use crate::application::services::terminal_output_counters::TerminalOutputCounters;
use crate::domain::events::terminal_exited::TerminalExited;
use crate::domain::model::terminal::TerminalId;
use crate::domain::repositories::terminal_repository::TerminalRepository;

/// Records a PTY process exit: forgets the terminal (its record and its output count, so
/// nothing of it stays in memory but its id among the bounded `ExitedTerminals`) and publishes
/// `TerminalExited` (once).
pub(crate) struct TerminalExitRecorder {
    repository: Arc<dyn TerminalRepository>,
    counters: Arc<TerminalOutputCounters>,
    exited: Arc<ExitedTerminals>,
    events: Arc<dyn EventBus<TerminalExited>>,
}

impl TerminalExitRecorder {
    pub(crate) fn new(
        repository: Arc<dyn TerminalRepository>,
        counters: Arc<TerminalOutputCounters>,
        exited: Arc<ExitedTerminals>,
        events: Arc<dyn EventBus<TerminalExited>>,
    ) -> Self {
        Self {
            repository,
            counters,
            exited,
            events,
        }
    }
}

impl PtyExitListener for TerminalExitRecorder {
    fn exited(&self, terminal_id: TerminalId, exit_code: u32) {
        if self.repository.get(terminal_id).is_none() {
            tracing::debug!(%terminal_id, "exit of an unknown terminal ignored");
            return;
        }
        // Remembered before its record goes: a lookup in between finds one or the other, so a
        // late call is told the terminal no longer runs, never that it does not exist.
        self.exited.remember(terminal_id);
        // Taking the record out claims the exit: a second report finds nothing. Forgotten
        // before publishing, so whoever hears `TerminalExited` no longer finds it running.
        let Some(mut terminal) = self.repository.remove(terminal_id) else {
            return;
        };
        self.counters.forget(terminal_id);
        let Some(event) = terminal.mark_exited(exit_code) else {
            return;
        };
        tracing::info!(%terminal_id, exit_code, "terminal exited");
        self.events.publish(event);
    }
}
