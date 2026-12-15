use serde::Serialize;

use crate::application::mappers::task_progress_view::count;
use crate::domain::model::task::Task;
use crate::domain::types::task_state::TaskState;

/// One task of a task list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskView {
    pub text: String,
    pub state: TaskState,
    /// Nesting among tasks (0 = top level).
    pub depth: u32,
    /// 1-based line in the file.
    pub line: u32,
}

impl From<&Task> for TaskView {
    fn from(task: &Task) -> Self {
        Self {
            text: task.text().to_owned(),
            state: task.state(),
            depth: count(task.depth()),
            line: count(task.line()),
        }
    }
}
