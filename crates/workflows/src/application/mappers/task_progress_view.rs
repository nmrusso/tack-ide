use serde::Serialize;

use crate::domain::model::task_list::TaskList;
use crate::domain::services::text_clipper::clip;
use crate::domain::types::artifact_limits::MAX_CURRENT_TASK_CHARS;

/// `done/total` of a task list, how many are blocked and the current (`[>]`) task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskProgressView {
    pub done: u32,
    pub total: u32,
    pub blocked: u32,
    /// The beginning of its text, ending in `…` when there is more.
    pub current: Option<String>,
}

impl From<&TaskList> for TaskProgressView {
    fn from(list: &TaskList) -> Self {
        Self {
            done: count(list.done()),
            total: count(list.total()),
            blocked: count(list.blocked()),
            current: list
                .current()
                .map(|task| clip(task.text(), MAX_CURRENT_TASK_CHARS).into_owned()),
        }
    }
}

pub(crate) fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
