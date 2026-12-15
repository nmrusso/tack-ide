use std::sync::Arc;

use crate::application::commands::poll_session_locations_command::PollSessionLocationsCommand;
use crate::application::ports::session_terminals::SessionTerminals;
use crate::application::services::session_changes::SessionChanges;
use crate::application::services::work_attribution::WorkAttribution;
use crate::domain::model::session::Session;

/// Shows each session followed through its process's folder (Codex, running) where that
/// process works now: the same rule as a hook's `cwd` (`SessionLocationChanged` when it moved),
/// and the move is work in the worktree it moved to (`SessionWorkContextChanged`).
#[derive(Clone)]
pub struct PollSessionLocationsHandler {
    changes: SessionChanges,
    terminals: Arc<dyn SessionTerminals>,
    attribution: WorkAttribution,
}

impl PollSessionLocationsHandler {
    pub(crate) fn new(
        changes: SessionChanges,
        terminals: Arc<dyn SessionTerminals>,
        attribution: WorkAttribution,
    ) -> Self {
        Self {
            changes,
            terminals,
            attribution,
        }
    }

    pub fn handle(&self, _command: PollSessionLocationsCommand) {
        let followed = self
            .changes
            .open_sessions()
            .into_iter()
            .filter(Session::follows_process_directory)
            .map(|session| session.id());
        for id in followed {
            let _changing = self.changes.lock();
            let Ok(mut session) = self.changes.find(id) else {
                continue;
            };
            let Some(cwd) = session
                .live_terminal()
                .and_then(|terminal| self.terminals.current_directory(terminal))
            else {
                continue;
            };
            let Some(moved) = session.observe_location(&cwd, self.changes.now()) else {
                continue;
            };
            let attributed = self.attribution.attribute(&mut session, &[cwd]);
            if let Err(error) = self.changes.save(session) {
                tracing::warn!(error = %shared::error_chain(&error), session_id = %id, "cannot save where the session works");
                continue;
            }
            tracing::info!(session_id = %id, cwd = %moved.cwd.display(), "session moved (polled)");
            self.changes.publish(moved);
            if let Some(attributed) = attributed {
                self.changes.publish(attributed);
            }
        }
    }
}
