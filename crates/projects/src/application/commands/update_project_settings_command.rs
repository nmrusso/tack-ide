use serde::Deserialize;

use crate::application::mappers::worktree_mode_view::WorktreeModeView;

/// Change a project's settings: whether new sessions get their own worktree and how it is
/// named (`{session}`, `{provider}` and literal text).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectSettingsCommand {
    pub project_id: String,
    pub worktree_mode: WorktreeModeView,
    pub worktree_name_template: String,
}
