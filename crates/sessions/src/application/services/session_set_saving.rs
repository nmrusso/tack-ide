use std::collections::HashSet;
use std::sync::Arc;

use projects::ProjectId;

use crate::application::services::session_changes::SessionChanges;
use crate::application::services::session_closing::SessionClosing;
use crate::application::validations::ids::session_id;
use crate::domain::events::session_sets_changed::SessionSetsChanged;
use crate::domain::model::session::Session;
use crate::domain::model::session_set::SessionSet;
use crate::domain::repositories::session_set_repository::SessionSetRepository;
use crate::domain::types::session_error::SessionError;
use shared::SessionId;

/// What saving sessions into a set (new or existing) shares: picking them, storing the set and
/// parking them.
#[derive(Clone)]
pub(crate) struct SessionSetSaving {
    changes: SessionChanges,
    sets: Arc<dyn SessionSetRepository>,
    closing: SessionClosing,
}

impl SessionSetSaving {
    pub(crate) fn new(
        changes: SessionChanges,
        sets: Arc<dyn SessionSetRepository>,
        closing: SessionClosing,
    ) -> Self {
        Self {
            changes,
            sets,
            closing,
        }
    }

    pub(crate) fn changes(&self) -> &SessionChanges {
        &self.changes
    }

    pub(crate) fn sets(&self) -> &dyn SessionSetRepository {
        self.sets.as_ref()
    }

    /// The sessions to save: the ones `ids` names (each once; the set checks they are open and
    /// of its project), else every open session of `project_id`. Hold the lock.
    pub(crate) fn members(
        &self,
        project_id: ProjectId,
        ids: Option<&[String]>,
    ) -> Result<Vec<Session>, SessionError> {
        let Some(ids) = ids else {
            return Ok(self
                .changes
                .open_sessions()
                .into_iter()
                .filter(|session| session.belongs_to(project_id))
                .collect());
        };
        let mut seen = HashSet::new();
        ids.iter()
            .map(|raw| {
                let id = session_id(raw)?;
                if !seen.insert(id) {
                    return Err(SessionError::DuplicateSession(raw.clone()));
                }
                self.changes.find(id)
            })
            .collect()
    }

    /// Saves `set` and announces `changed`. Hold the lock.
    pub(crate) fn store(
        &self,
        set: SessionSet,
        changed: SessionSetsChanged,
    ) -> Result<(), SessionError> {
        self.sets.save(set)?;
        self.changes.publish(changed);
        Ok(())
    }

    /// Closes the sessions holding `set`'s entries (parking: their processes stop, their
    /// conversations stay resumable). One that cannot be closed or stopped is logged and the
    /// rest are closed anyway: the set is saved already. Without the lock.
    pub(crate) fn park(&self, set: &SessionSet) {
        for id in set.entries().iter().filter_map(|entry| entry.session_id) {
            if let Err(error) = self.closing.close(id) {
                tracing::warn!(error = %shared::error_chain(&error), session_id = %id, set_id = %set.id(), "a parked session could not be closed");
            }
        }
        tracing::info!(set_id = %set.id(), sessions = set.entries().len(), "session set parked");
    }

    /// Closes session `id`, the one `set` was just saved from. When it stays open (closing it
    /// could not be saved) the set goes too, so it is not listed as put away while it runs, and
    /// the failure is returned. One that closed but whose process could not be stopped is only
    /// logged. Without the lock.
    pub(crate) fn close_saved(&self, set: &SessionSet, id: SessionId) -> Result<(), SessionError> {
        let Err(error) = self.closing.close(id) else {
            return Ok(());
        };
        let _changing = self.changes.lock();
        if !self.changes.find(id)?.is_open() {
            tracing::warn!(error = %shared::error_chain(&error), session_id = %id, "the process of a session saved for later could not be stopped");
            return Ok(());
        }
        match self.sets.delete(set.id()) {
            Ok(()) => self.changes.publish(set.delete()),
            Err(undo) => {
                tracing::warn!(error = %shared::error_chain(&undo), set_id = %set.id(), "a session that stayed open is still listed as saved for later");
            }
        }
        Err(error)
    }
}
