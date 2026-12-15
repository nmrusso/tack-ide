use tauri::State;

use crate::application::mappers::recent_project_view::RecentProjectView;
use crate::application::queries::list_recent_projects_query::ListRecentProjectsQuery;
use crate::wiring::ProjectHandlers;

/// The most recently opened projects (open ones flagged), most recent first, at most 10.
#[tauri::command]
pub fn list_recent_projects(projects: State<'_, ProjectHandlers>) -> Vec<RecentProjectView> {
    projects
        .list_recent_projects
        .handle(ListRecentProjectsQuery {})
}
