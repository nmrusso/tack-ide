use serde::Deserialize;

/// What the user chose in the New session dialog of a project whose worktree mode is `ask`:
/// whether the session gets its own worktree, and its name (absent or blank: from the
/// project's `worktreeNameTemplate`). With mode `create`, only `name` is read; with `off`,
/// nothing is.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeChoiceView {
    pub create: bool,
    #[serde(default)]
    #[specta(optional)]
    pub name: Option<String>,
}
