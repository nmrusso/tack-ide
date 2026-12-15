use providers::{LaunchOptionsView, ProviderKindView};
use serde::Serialize;

use crate::domain::model::session_set_entry::SessionSetEntry;

/// One session of a set, as the UI sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionSetEntryView {
    /// The id the session had when the set was saved: the key the set's `layoutJson` names its
    /// pane by.
    pub layout_slot: String,
    /// `null` (or absent) only for a session an older app saved without one.
    #[specta(optional)]
    pub name: Option<String>,
    pub provider: ProviderKindView,
    /// The CLI options it comes back with.
    pub launch_options: LaunchOptionsView,
    /// Its options let the agent act without asking or outside a sandbox: flag it.
    pub dangerous: bool,
    /// Where its CLI was launched: where its conversation resumes.
    pub cwd: String,
    /// The worktree its work last landed in; `null` (or absent) when none was attributed.
    #[specta(optional)]
    pub worktree: Option<String>,
    /// Its CLI's conversation id (Claude `--resume`, Codex `resume`); `null` (or absent): it
    /// comes back as a new conversation.
    #[specta(optional)]
    pub conversation_id: Option<String>,
    /// The session holding it now (the one it was saved from, then the one its last restore
    /// brought back); `null` (or absent) when it cannot be told. A set is the active one of its
    /// project while one of these is open.
    #[specta(optional)]
    pub session_id: Option<String>,
}

impl From<&SessionSetEntry> for SessionSetEntryView {
    fn from(entry: &SessionSetEntry) -> Self {
        Self {
            layout_slot: entry.layout_slot.clone(),
            name: entry.name.as_ref().map(|name| name.as_str().to_owned()),
            provider: entry.provider.into(),
            launch_options: (&entry.launch_options).into(),
            dangerous: entry.launch_options.is_dangerous(),
            cwd: entry.cwd.display().to_string(),
            worktree: entry
                .worktree
                .as_ref()
                .map(|worktree| worktree.display().to_string()),
            conversation_id: entry
                .conversation_id
                .as_ref()
                .map(|id| id.as_str().to_owned()),
            session_id: entry.session_id.map(|id| id.to_string()),
        }
    }
}
