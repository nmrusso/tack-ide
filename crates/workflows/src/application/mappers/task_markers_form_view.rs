use serde::Serialize;

use crate::domain::model::task_syntax::TaskSyntax;
use crate::domain::types::profile_document::TasksSection;

/// The checkbox markers of a `tasks` artifact as the settings form shows them (the defaults
/// where the profile gives none), and optionally the heading its tasks are under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskMarkersFormView {
    pub pending: String,
    pub in_progress: String,
    pub done: String,
    pub blocked: String,
    pub section: Option<String>,
}

impl From<Option<&TasksSection>> for TaskMarkersFormView {
    fn from(given: Option<&TasksSection>) -> Self {
        let marker = |pick: fn(&TasksSection) -> Option<&String>, default: &str| {
            given
                .and_then(pick)
                .cloned()
                .unwrap_or_else(|| default.to_owned())
        };
        Self {
            pending: marker(|tasks| tasks.pending.as_ref(), TaskSyntax::DEFAULT_PENDING),
            in_progress: marker(
                |tasks| tasks.in_progress.as_ref(),
                TaskSyntax::DEFAULT_IN_PROGRESS,
            ),
            done: marker(|tasks| tasks.done.as_ref(), TaskSyntax::DEFAULT_DONE),
            blocked: marker(|tasks| tasks.blocked.as_ref(), TaskSyntax::DEFAULT_BLOCKED),
            section: given.and_then(|tasks| tasks.section.clone()),
        }
    }
}
