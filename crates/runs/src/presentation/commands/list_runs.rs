use tauri::State;

use crate::application::mappers::run_view::RunView;
use crate::application::queries::list_runs_query::ListRunsQuery;
use crate::wiring::RunHandlers;

/// Every run of this app's run (all projects), oldest first.
#[tauri::command]
pub fn list_runs(runs: State<'_, RunHandlers>, query: ListRunsQuery) -> Vec<RunView> {
    runs.list_runs.handle(query)
}
