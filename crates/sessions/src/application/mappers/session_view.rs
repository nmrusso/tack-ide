use providers::{LaunchOptionsView, ProviderKindView};
use serde::Serialize;

use crate::application::mappers::session_status_view::SessionStatusView;
use crate::domain::model::session::Session;
use crate::domain::types::session_snapshot::SessionSnapshot;

/// A session as the UI sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub id: String,
    pub project_id: String,
    pub provider: ProviderKindView,
    /// The user's, or a default one ("Claude 1", "Codex 2"); `null` (or absent) only for a
    /// session an older app saved without one.
    #[specta(optional)]
    pub name: Option<String>,
    /// Where its CLI runs (the project root).
    pub cwd: String,
    /// The CLI's own session id (Claude's `--session-id`); `null` (or absent) for Codex.
    #[specta(optional)]
    pub provider_session_id: Option<String>,
    pub status: SessionStatusView,
    /// The terminal its CLI runs in, which `writeTerminal` / `resizeTerminal` address. Only while
    /// it is running: `null` while starting, after its CLI ended, or once closed. A restart gives
    /// it a new one.
    #[specta(optional)]
    pub terminal_id: Option<String>,
    /// Position of its tab among the open sessions (ascending).
    pub tab_order: u32,
    /// The CLI options it is launched with (also on restart and resume).
    pub launch_options: LaunchOptionsView,
    /// The worktree of its project its main agent last moved to, by folder; `null` (or absent)
    /// until it moved into one (it works at `cwd`). A subagent's work never changes it. Changes
    /// arrive as `session-changed` `workContextChanged`.
    #[specta(optional)]
    pub active_worktree: Option<String>,
    /// The worktree it works in, by folder: the linked worktree its main agent last moved
    /// into, kept while it works in the main one or in no worktree, and across restarts and
    /// sets; `null` (or absent) until it moved into one. Its pull request is this worktree's.
    /// Changes arrive as `session-changed` `workContextChanged`.
    #[specta(optional)]
    pub work_worktree: Option<String>,
    /// Its options let the agent act without asking or outside a sandbox (Claude
    /// `bypassPermissions`, Codex `danger-full-access` or the bypass): flag it.
    pub dangerous: bool,
}

impl From<&Session> for SessionView {
    fn from(session: &Session) -> Self {
        Self {
            terminal_id: session
                .live_terminal()
                .map(|terminal| terminal.as_str().to_owned()),
            active_worktree: session
                .active_worktree()
                .map(|worktree| worktree.display().to_string()),
            ..Self::from(&session.snapshot())
        }
    }
}

/// A session as it was kept or created: no terminal, at no worktree (a snapshot has neither),
/// working in the worktree it worked in.
impl From<&SessionSnapshot> for SessionView {
    fn from(session: &SessionSnapshot) -> Self {
        Self {
            id: session.id.to_string(),
            project_id: session.project_id.to_string(),
            provider: session.provider.into(),
            name: session.name.as_ref().map(|name| name.as_str().to_owned()),
            cwd: session.cwd.display().to_string(),
            provider_session_id: session
                .provider_session_id
                .as_ref()
                .map(|id| id.as_str().to_owned()),
            status: (&session.status).into(),
            terminal_id: None,
            tab_order: session.tab_order,
            launch_options: (&session.launch_options).into(),
            active_worktree: None,
            work_worktree: session
                .work_worktree
                .as_ref()
                .map(|worktree| worktree.display().to_string()),
            dangerous: session.launch_options.is_dangerous(),
        }
    }
}
