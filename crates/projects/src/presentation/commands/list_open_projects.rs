use tauri::State;

use crate::application::mappers::project_view::ProjectView;
use crate::application::queries::list_open_projects_query::ListOpenProjectsQuery;
use crate::wiring::ProjectHandlers;

/// The open projects, in the order they were opened.
#[tauri::command]
pub fn list_open_projects(projects: State<'_, ProjectHandlers>) -> Vec<ProjectView> {
    projects.list_open_projects.handle(ListOpenProjectsQuery {})
}
