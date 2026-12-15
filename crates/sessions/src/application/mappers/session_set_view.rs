use serde::Serialize;

use crate::application::mappers::session_set_entry_view::SessionSetEntryView;
use crate::application::mappers::session_set_kind_view::SessionSetKindView;
use crate::domain::model::session_set::SessionSet;

/// A session set, as the sidebar ("Saved sets", or "Saved for later" for a single one) and the
/// palette list it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionSetView {
    pub id: String,
    pub project_id: String,
    /// `"group"`, or `"single"` (one session saved for later).
    pub kind: SessionSetKindView,
    pub name: String,
    /// When it was first saved, in milliseconds since the Unix epoch (UTC).
    #[specta(type = specta_typescript::Number)]
    pub created_at: i64,
    /// When its sessions were last saved into it (the "saved" date), in milliseconds since the
    /// Unix epoch (UTC).
    #[specta(type = specta_typescript::Number)]
    pub updated_at: i64,
    pub session_count: u32,
    /// Its sessions, in tab order.
    pub entries: Vec<SessionSetEntryView>,
    /// The pane arrangement it was saved with, as the UI gave it.
    pub layout_json: String,
}

impl From<&SessionSet> for SessionSetView {
    fn from(set: &SessionSet) -> Self {
        Self {
            id: set.id().to_string(),
            project_id: set.project_id().to_string(),
            kind: set.kind().into(),
            name: set.name().as_str().to_owned(),
            created_at: set.created_at().as_millis(),
            updated_at: set.updated_at().as_millis(),
            session_count: u32::try_from(set.entries().len()).unwrap_or(u32::MAX),
            entries: set
                .entries()
                .iter()
                .map(SessionSetEntryView::from)
                .collect(),
            layout_json: set.layout().to_owned(),
        }
    }
}
