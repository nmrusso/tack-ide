use serde::Serialize;

use crate::application::mappers::project_worktree_view::ProjectWorktreeView;
use crate::domain::events::project_worktrees_changed::ProjectWorktreesChanged;

/// `ProjectWorktreesChanged` as a typed Tauri event (`project-worktrees-changed`): a worktree
/// of the project's repository was added or removed (inside or outside the app), or one changed
/// branch or lock; `worktrees` is the whole list now, the main one first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "project-worktrees-changed")]
pub struct ProjectWorktreesChangedEvent {
    pub project_id: String,
    pub worktrees: Vec<ProjectWorktreeView>,
}

impl From<&ProjectWorktreesChanged> for ProjectWorktreesChangedEvent {
    fn from(event: &ProjectWorktreesChanged) -> Self {
        Self {
            project_id: event.project_id.to_string(),
            worktrees: event
                .worktrees
                .iter()
                .map(ProjectWorktreeView::from)
                .collect(),
        }
    }
}
