use serde::Serialize;

use crate::domain::types::session_set_kind::SessionSetKind;

/// What a saved set is, for the UI: `"group"` (a project's sessions put away together) or
/// `"single"` (one session saved for later).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum SessionSetKindView {
    Group,
    Single,
}

impl From<SessionSetKind> for SessionSetKindView {
    fn from(kind: SessionSetKind) -> Self {
        match kind {
            SessionSetKind::Group => Self::Group,
            SessionSetKind::Single => Self::Single,
        }
    }
}
