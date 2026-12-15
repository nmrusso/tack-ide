use serde::Serialize;

/// What a `NotebookEdit` does with its cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum NotebookEditModeView {
    /// The cell's source becomes the new one.
    Replace,
    /// A new cell after the given one (at the start without one).
    Insert,
    Delete,
}

impl NotebookEditModeView {
    /// The mode Claude names `name`; `None` for one the app does not know.
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "replace" => Some(Self::Replace),
            "insert" => Some(Self::Insert),
            "delete" => Some(Self::Delete),
            _ => None,
        }
    }
}
