use serde::Serialize;

use crate::application::mappers::worktree_mode_view::WorktreeModeView;
use crate::domain::model::project::Project;

/// A project as the UI sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProjectView {
    pub id: String,
    /// The folder's name.
    pub name: String,
    /// Canonical absolute path of the folder.
    pub root: String,
    /// Whether new sessions get their own worktree (`off` by default).
    pub worktree_mode: WorktreeModeView,
    /// How that worktree is named: text plus `{session}` / `{provider}` (default `{session}`).
    pub worktree_name_template: String,
    /// Whether the user trusts the folder and its worktrees (a new project is not trusted).
    pub trusted: bool,
}

impl From<&Project> for ProjectView {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id().to_string(),
            name: project.name().to_owned(),
            root: project.root().as_path().display().to_string(),
            worktree_mode: project.worktree_settings().mode.into(),
            worktree_name_template: project
                .worktree_settings()
                .name_template
                .as_str()
                .to_owned(),
            trusted: project.is_trusted(),
        }
    }
}
