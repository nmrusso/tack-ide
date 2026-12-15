use serde::Serialize;

use crate::application::mappers::task_list_view::TaskListView;

/// Several task lists of one place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskListsView {
    /// In the order they were asked for. One that cannot be read is not here (it is logged), nor
    /// one there was no room for (`isCut`).
    pub lists: Vec<TaskListView>,
    /// Together they have more than one answer holds: some lists are missing, or miss tasks (those
    /// say so themselves too).
    pub is_cut: bool,
}
