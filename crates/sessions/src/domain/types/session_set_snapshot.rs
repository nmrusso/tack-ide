use projects::ProjectId;
use shared::Timestamp;

use crate::domain::model::session_set::SessionSetId;
use crate::domain::model::session_set_entry::SessionSetEntry;
use crate::domain::model::session_set_name::SessionSetName;
use crate::domain::types::session_set_kind::SessionSetKind;

/// What is kept of a session set (TECHNICAL.md §6 `session_sets`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSetSnapshot {
    pub id: SessionSetId,
    pub project_id: ProjectId,
    pub kind: SessionSetKind,
    pub name: SessionSetName,
    pub entries: Vec<SessionSetEntry>,
    /// The UI's pane arrangement (opaque JSON).
    pub layout: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
