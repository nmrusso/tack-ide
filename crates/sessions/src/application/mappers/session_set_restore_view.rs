use serde::Serialize;

use crate::application::mappers::session_set_entry_restore_view::SessionSetEntryRestoreView;

/// What restoring a session set gave: one result per entry, in the set's order, and whether the
/// set was deleted ("restore and forget").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionSetRestoreView {
    pub set_id: String,
    /// The pane arrangement it was saved with (sessions named by `layoutSlot`).
    pub layout_json: String,
    pub forgotten: bool,
    pub entries: Vec<SessionSetEntryRestoreView>,
}
