use serde::Serialize;

/// Where a task of a task list stands, from its checkbox marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum TaskState {
    Pending,
    InProgress,
    Done,
    Blocked,
}
