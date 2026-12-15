use serde::Serialize;

use crate::application::mappers::task_progress_view::TaskProgressView;
use crate::application::mappers::task_view::TaskView;
use crate::domain::model::task_list::TaskList;

/// A task list file: its progress and its tasks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskListView {
    pub artifact_id: String,
    pub path: String,
    pub exists: bool,
    /// Counts every task of the file, the ones left out of `tasks` too.
    pub progress: TaskProgressView,
    pub tasks: Vec<TaskView>,
    /// Tasks were left out (`progress.total` says how many there are), or a text was shortened
    /// (it ends in `…`).
    pub is_cut: bool,
}

impl TaskListView {
    /// `list` (`None`: the file does not exist) with its first `kept` tasks.
    pub(crate) fn new(artifact_id: &str, path: &str, list: Option<&TaskList>, kept: usize) -> Self {
        let empty = TaskList::default();
        let tasks = list.unwrap_or(&empty);
        Self {
            artifact_id: artifact_id.to_owned(),
            path: path.to_owned(),
            exists: list.is_some(),
            progress: TaskProgressView::from(tasks),
            tasks: tasks
                .tasks()
                .iter()
                .take(kept)
                .map(TaskView::from)
                .collect(),
            is_cut: tasks.is_cut() || kept < tasks.tasks().len(),
        }
    }
}
