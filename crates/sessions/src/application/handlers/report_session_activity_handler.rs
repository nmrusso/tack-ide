use crate::application::commands::report_session_activity_command::ReportSessionActivityCommand;
use crate::application::services::session_changes::SessionChanges;
use crate::application::services::work_attribution::WorkAttribution;
use crate::domain::types::activity_timings::ActivityTimings;
use crate::domain::types::session_error::SessionError;

/// Applies a report of a session's CLI (the rules are `Session`'s: one fired before the last
/// applied is stale) and saves it; publishes `ProviderSessionBound` when the CLI session id it is
/// resumed with changed (Codex's `thread-id`, Claude after `/clear`), `SessionLocationChanged`
/// when its main agent works in another folder (a worktree), `SessionWorkContextChanged` when
/// that folder is in another worktree of its project (only its own moves count: a subagent's
/// work or the paths a tool call touches never move the session), then `SessionStatusChanged`,
/// then `SessionAttentionRequested` when the change asks for it.
#[derive(Clone)]
pub struct ReportSessionActivityHandler {
    changes: SessionChanges,
    timings: ActivityTimings,
    attribution: WorkAttribution,
}

impl ReportSessionActivityHandler {
    pub(crate) fn new(
        changes: SessionChanges,
        timings: ActivityTimings,
        attribution: WorkAttribution,
    ) -> Self {
        Self {
            changes,
            timings,
            attribution,
        }
    }

    /// Fails with `SessionNotFound` for a report of a session the app does not have, and (changing
    /// nothing) when the session cannot be saved.
    pub fn handle(&self, command: ReportSessionActivityCommand) -> Result<(), SessionError> {
        let _changing = self.changes.lock();
        let mut session = self.changes.find(command.report.session_id)?;
        // Saved even without a status change: the session records that its CLI reports.
        let outcome = session.report_activity(&command.report, &self.timings);
        let attributed = outcome.moved.as_ref().and_then(|moved| {
            self.attribution
                .attribute(&mut session, std::slice::from_ref(&moved.cwd))
        });
        self.changes.save(session)?;
        if let Some(bound) = outcome.bound {
            tracing::info!(session_id = %bound.session_id, provider_session_id = %bound.provider_session_id.as_str(), "CLI session id reported");
            self.changes.publish(bound);
        }
        if let Some(moved) = outcome.moved {
            tracing::info!(session_id = %moved.session_id, cwd = %moved.cwd.display(), "session moved");
            self.changes.publish(moved);
        }
        if let Some(attributed) = attributed {
            tracing::debug!(session_id = %attributed.session_id, worktree = %attributed.worktree.display(), "session works in another worktree");
            self.changes.publish(attributed);
        }
        if let Some(update) = outcome.update {
            self.changes.publish_update(update);
        }
        Ok(())
    }
}
