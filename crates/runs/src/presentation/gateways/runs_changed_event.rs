use serde::Serialize;

use crate::application::mappers::run_view::RunView;
use crate::domain::events::runs_changed::RunsChanged;

/// `RunsChanged` as a typed Tauri event for the UI (`runs-changed`): every run now.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "runs-changed")]
pub struct RunsChangedEvent {
    pub runs: Vec<RunView>,
}

impl From<&RunsChanged> for RunsChangedEvent {
    fn from(event: &RunsChanged) -> Self {
        Self {
            runs: event.runs.iter().map(RunView::from).collect(),
        }
    }
}
