use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::application::commands::restore_session_set_command::RestoreSessionSetCommand;
use crate::application::mappers::session_set_entry_error_view::SessionSetEntryErrorView;
use crate::application::mappers::session_set_entry_restore_view::SessionSetEntryRestoreView;
use crate::application::mappers::session_set_restore_view::SessionSetRestoreView;
use crate::application::ports::project_roots::ProjectRoots;
use crate::application::services::session_set_saving::SessionSetSaving;
use crate::application::validations::ids::session_set_id;
use crate::domain::model::session::Session;
use crate::domain::model::session_set::SessionSet;
use crate::domain::types::session_error::SessionError;
use shared::SessionId;

/// Brings a session set back: one session per entry (`Session::from_set_entry`: open,
/// awaiting its launch, after the open sessions' tabs), each published as `SessionCreated`, at
/// the entry's folder or, when that is gone, its project's root. It is the closed session the
/// entry was saved from, with its id (what is kept by session, its review comments, is still
/// its own), or a new one while that one is open. Nothing is launched here: the
/// UI launches each with its own output channel (`RestoreSession` resumes its conversation,
/// `RestartSession` starts one without a conversation fresh). Then the set is deleted
/// (`forget`) or kept with its entries held by those sessions; `SessionSetsChanged` either way.
///
/// The project's open sessions are not touched. Refused with `SessionSetNotFound` when the set
/// is gone and `ProjectNotOpen` when its project is not open; when no entry could be saved, with
/// the first entry's error (nothing changed).
///
/// Blocking (asks the filesystem, writes the database): async entry points run it on a blocking
/// thread, which is why it is `Clone`.
#[derive(Clone)]
pub struct RestoreSessionSetHandler {
    saving: SessionSetSaving,
    projects: Arc<dyn ProjectRoots>,
}

impl RestoreSessionSetHandler {
    pub(crate) fn new(saving: SessionSetSaving, projects: Arc<dyn ProjectRoots>) -> Self {
        Self { saving, projects }
    }

    pub fn handle(
        &self,
        command: RestoreSessionSetCommand,
    ) -> Result<SessionSetRestoreView, SessionError> {
        let id = session_set_id(&command.set_id)?;
        let set = self
            .saving
            .sets()
            .get(id)?
            .ok_or(SessionError::SessionSetNotFound(id))?;
        let root = self
            .projects
            .open_project_root(set.project_id())
            .ok_or_else(|| SessionError::ProjectNotOpen(set.project_id().to_string()))?;
        // Where each comes back (asks the filesystem: before the lock).
        let folders = self.folders(&set, &root);

        let _changing = self.saving.changes().lock();
        let mut set = self
            .saving
            .sets()
            .get(id)?
            .ok_or(SessionError::SessionSetNotFound(id))?;
        let mut tab_order = self
            .saving
            .changes()
            .open_sessions()
            .last()
            .map_or(0, |last| last.tab_order().saturating_add(1));
        let now = self.saving.changes().now();
        let mut holders = Vec::with_capacity(set.entries().len());
        let mut results = Vec::with_capacity(set.entries().len());
        let mut first_error = None;
        for (entry, (cwd, cwd_missing)) in set.entries().iter().zip(folders) {
            let layout_slot = entry.layout_slot.clone();
            let session_id = entry
                .session_id
                .filter(|id| !self.is_open(*id))
                .unwrap_or_else(SessionId::new);
            let (session, created) =
                Session::from_set_entry(session_id, set.project_id(), entry, cwd, tab_order, now);
            match self.saving.changes().save(session.clone()) {
                Ok(()) => {
                    self.saving.changes().publish(created);
                    tab_order = tab_order.saturating_add(1);
                    holders.push(Some(session.id()));
                    if cwd_missing {
                        tracing::info!(session_id = %session.id(), missing = %entry.cwd.display(), "a restored session's folder is gone: it comes back at its project's root");
                    }
                    let session_id = session.id().to_string();
                    let cwd = session.cwd().display().to_string();
                    results.push(if entry.resumes_conversation() {
                        SessionSetEntryRestoreView::Resume {
                            layout_slot,
                            session_id,
                            cwd,
                            cwd_missing,
                        }
                    } else {
                        SessionSetEntryRestoreView::Fresh {
                            layout_slot,
                            session_id,
                            cwd,
                            cwd_missing,
                        }
                    });
                }
                Err(error) => {
                    tracing::warn!(error = %shared::error_chain(&error), set_id = %id, %layout_slot, "a session of a set could not be restored");
                    holders.push(None);
                    results.push(SessionSetEntryRestoreView::Failed {
                        layout_slot,
                        error: SessionSetEntryErrorView::from(&error),
                        message: error.to_string(),
                    });
                    first_error.get_or_insert(error);
                }
            }
        }
        if holders.iter().all(Option::is_none)
            && let Some(error) = first_error
        {
            return Err(error);
        }

        let changed = if command.forget {
            let changed = set.delete();
            self.saving.sets().delete(id)?;
            changed
        } else {
            let changed = set.restored_as(&holders);
            self.saving.sets().save(set.clone())?;
            changed
        };
        self.saving.changes().publish(changed);
        tracing::info!(set_id = %id, sessions = holders.iter().flatten().count(), forget = command.forget, "session set restored");
        Ok(SessionSetRestoreView {
            set_id: id.to_string(),
            layout_json: set.layout().to_owned(),
            forgotten: command.forget,
            entries: results,
        })
    }

    /// Where each entry comes back: its folder, or `root` when that is gone (`true`).
    fn folders(&self, set: &SessionSet, root: &Path) -> Vec<(PathBuf, bool)> {
        set.entries()
            .iter()
            .map(|entry| {
                if self.projects.root_exists(&entry.cwd) {
                    (entry.cwd.clone(), false)
                } else {
                    (root.to_owned(), true)
                }
            })
            .collect()
    }

    fn is_open(&self, id: SessionId) -> bool {
        self.saving
            .changes()
            .find(id)
            .is_ok_and(|session| session.is_open())
    }
}
