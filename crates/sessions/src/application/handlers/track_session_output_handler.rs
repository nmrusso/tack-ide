use std::sync::Arc;

use crate::application::commands::track_session_output_command::TrackSessionOutputCommand;
use crate::application::ports::session_terminals::SessionTerminals;
use crate::application::services::session_changes::SessionChanges;
use crate::domain::types::activity_timings::ActivityTimings;

/// Shows each running session its terminal's output count now (the rules are `Session`'s);
/// publishes the status changes and the attention they ask for. Runs every half second: each
/// session is changed in place and written only when its status changed.
#[derive(Clone)]
pub struct TrackSessionOutputHandler {
    changes: SessionChanges,
    terminals: Arc<dyn SessionTerminals>,
    timings: ActivityTimings,
}

impl TrackSessionOutputHandler {
    pub(crate) fn new(
        changes: SessionChanges,
        terminals: Arc<dyn SessionTerminals>,
        timings: ActivityTimings,
    ) -> Self {
        Self {
            changes,
            terminals,
            timings,
        }
    }

    pub fn handle(&self, _command: TrackSessionOutputCommand) {
        for (id, terminal) in self.changes.running_terminals() {
            let _changing = self.changes.lock();
            let Some(bytes) = self.terminals.output_bytes(&terminal) else {
                continue;
            };
            let now = self.changes.now();
            let mut update = None;
            let saved = self.changes.update(id, |session| {
                // Restarted since it was listed: that count is another CLI's.
                if !session.runs_in(&terminal) {
                    return false;
                }
                update = session.observe_output(bytes, now, &self.timings);
                update.is_some()
            });
            if let Err(error) = saved {
                // Changed anyway (its CLI did that): written with its next change.
                tracing::warn!(error = %shared::error_chain(&error), session_id = %id, "cannot save the session's activity");
            }
            if let Some(update) = update {
                self.changes.publish_update(update);
            }
        }
    }
}
