use providers::{LaunchOptionsView, ProviderKindView};
use serde::Deserialize;

use crate::application::mappers::worktree_choice_view::WorktreeChoiceView;

/// Start a new session of `provider` at the root of an open project, in a terminal of
/// `cols` × `rows`; in a new worktree of it (`<root>/.claude/worktrees/<name>`, on a new
/// branch) when the project's worktree mode is `create`, or `ask` and `worktree.create`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CreateSessionCommand {
    pub project_id: String,
    pub provider: ProviderKindView,
    /// Optional; absent or blank gives it a default name ("Claude 1", "Codex 2"). Trimmed, at
    /// most 60 characters.
    #[specta(optional)]
    pub name: Option<String>,
    /// The CLI options to launch it with (they must be `provider`'s); absent: the project's
    /// last ones for that provider (`defaultLaunchOptions`). Remembered for the next one.
    #[serde(default)]
    #[specta(optional)]
    pub launch_options: Option<LaunchOptionsView>,
    /// The New session dialog's worktree choice (projects in mode `ask`; a name for `create`).
    #[serde(default)]
    #[specta(optional)]
    pub worktree: Option<WorktreeChoiceView>,
    pub cols: u16,
    pub rows: u16,
}
