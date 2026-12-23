use projects::ProjectId;

use crate::domain::model::session_set::{SessionSet, SessionSetId};
use crate::domain::types::session_error::SessionError;
use shared::SessionId;

/// Port: where session sets live (they outlive the app's runs). A save or delete that cannot be
/// persisted changes nothing and fails with `StorageReadOnly` (the database only accepts reads)
/// or `Storage`; so does a read that fails.
pub(crate) trait SessionSetRepository: Send + Sync {
    /// Inserts it, or replaces the one with its id.
    fn save(&self, set: SessionSet) -> Result<(), SessionError>;
    fn get(&self, id: SessionSetId) -> Result<Option<SessionSet>, SessionError>;
    /// The sets of `project_id`, in no particular order.
    fn of_project(&self, project_id: ProjectId) -> Result<Vec<SessionSet>, SessionError>;
    /// A set of `project_id` can bring session `session_id` back; also when one of them, or all,
    /// cannot be read.
    fn may_hold(&self, project_id: ProjectId, session_id: SessionId) -> bool;
    /// Deleting one that is not there does nothing.
    fn delete(&self, id: SessionSetId) -> Result<(), SessionError>;
}
