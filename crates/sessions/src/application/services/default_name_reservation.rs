use std::sync::{Arc, Mutex};

use shared::MutexExt;

use projects::ProjectId;

use crate::domain::model::session_name::SessionName;

/// The default names handed out to sessions not saved yet, per project.
pub(crate) type ReservedNames = Arc<Mutex<Vec<(ProjectId, SessionName)>>>;

/// A default session name held for a session being created (its worktree may take a while
/// before it is saved): no other session gets it meanwhile. Released when dropped, once the
/// session is saved (then its own name keeps it taken) or its creation failed.
pub(crate) struct DefaultNameReservation {
    project_id: ProjectId,
    name: SessionName,
    reserved: ReservedNames,
}

impl DefaultNameReservation {
    /// Holds `name` for `project_id` in `reserved`.
    pub(crate) fn hold(project_id: ProjectId, name: SessionName, reserved: ReservedNames) -> Self {
        reserved.lock_unpoisoned().push((project_id, name.clone()));
        Self {
            project_id,
            name,
            reserved,
        }
    }

    pub(crate) fn name(&self) -> &SessionName {
        &self.name
    }
}

impl Drop for DefaultNameReservation {
    fn drop(&mut self) {
        let mut reserved = self.reserved.lock_unpoisoned();
        if let Some(index) = reserved
            .iter()
            .position(|(project_id, name)| *project_id == self.project_id && *name == self.name)
        {
            reserved.swap_remove(index);
        }
    }
}
