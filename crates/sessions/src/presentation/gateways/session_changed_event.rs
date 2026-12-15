use serde::Serialize;

use crate::application::mappers::location_source_view::LocationSourceView;
use crate::application::mappers::session_location_view::SessionLocationView;
use crate::application::mappers::session_status_view::SessionStatusView;
use crate::application::mappers::session_view::SessionView;
use crate::domain::events::session_event::SessionEvent;

/// Every change of a session, as one typed Tauri event (`session-changed`), in the order the
/// changes happened: `{ change: "created", session }`, `{ change: "renamed", sessionId, name }`,
/// `{ change: "statusChanged", sessionId, status, terminalId }`,
/// `{ change: "closed", sessionId, projectId }`, `{ change: "suspended", sessionId, projectId }`
/// (its project was closed: its tab goes away, it stays offered for restore),
/// `{ change: "locationChanged", sessionId, cwd, branch, source, since }` (its CLI's main agent
/// reported working in another folder: it entered or left a worktree; `branch` is `null`
/// outside a git repository; `source` and `since` say what moved it and when, see
/// `SessionLocationView`),
/// `{ change: "workContextChanged", sessionId, worktreePath, workWorktree }` (its main agent
/// moved into another worktree of its project, `workWorktree` the worktree it works in now; a
/// subagent's work never sends it),
/// `{ change: "resync" }` (changes were lost on the way: fetch `listOpenSessions` again) or
/// `{ change: "providerSessionBound", sessionId, providerSessionId }` (the CLI session id it is
/// resumed with is new: a Codex session's was found, a Claude session's changed after
/// `/clear`). `terminalId` is the session's terminal from then on (see
/// `SessionView::terminal_id`): set when it becomes running, a new one after a restart, `null`
/// otherwise.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(
    tag = "change",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[tauri_specta(event_name = "session-changed")]
pub enum SessionChangedEvent {
    Created {
        session: SessionView,
    },
    Renamed {
        session_id: String,
        name: String,
    },
    StatusChanged {
        session_id: String,
        status: SessionStatusView,
        #[specta(optional)]
        terminal_id: Option<String>,
    },
    Closed {
        session_id: String,
        project_id: String,
    },
    Suspended {
        session_id: String,
        project_id: String,
    },
    LocationChanged {
        session_id: String,
        cwd: String,
        branch: Option<String>,
        source: LocationSourceView,
        since: f64,
    },
    WorkContextChanged {
        session_id: String,
        worktree_path: String,
        /// The worktree it works in now (`SessionView::work_worktree`).
        #[specta(optional)]
        work_worktree: Option<String>,
    },
    ProviderSessionBound {
        session_id: String,
        provider_session_id: String,
    },
    Resync,
}

impl SessionChangedEvent {
    /// A session moved: where it works now and the branch there.
    pub(crate) fn location_changed(session_id: String, location: SessionLocationView) -> Self {
        Self::LocationChanged {
            session_id,
            cwd: location.cwd,
            branch: location.branch,
            source: location.source,
            since: location.since,
        }
    }

    /// The UI's view of `event`; `None` for what is not a change of the session itself (a
    /// request for the user's attention becomes an OS notification instead; a project's session
    /// sets have their own event) and for a move, which needs its branch (`location_changed`).
    pub(crate) fn of(event: SessionEvent) -> Option<Self> {
        Some(match event {
            SessionEvent::Created(created) => Self::Created {
                session: SessionView::from(&created.session),
            },
            SessionEvent::Renamed(renamed) => Self::Renamed {
                session_id: renamed.session_id.to_string(),
                name: renamed.name.as_str().to_owned(),
            },
            SessionEvent::StatusChanged(changed) => Self::StatusChanged {
                session_id: changed.session_id.to_string(),
                status: SessionStatusView::from(&changed.status),
                terminal_id: changed
                    .terminal
                    .map(|terminal| terminal.as_str().to_owned()),
            },
            SessionEvent::Closed(closed) => Self::Closed {
                session_id: closed.session_id.to_string(),
                project_id: closed.project_id.to_string(),
            },
            SessionEvent::Suspended(suspended) => Self::Suspended {
                session_id: suspended.session_id.to_string(),
                project_id: suspended.project_id.to_string(),
            },
            SessionEvent::WorkContextChanged(changed) => Self::WorkContextChanged {
                session_id: changed.session_id.to_string(),
                worktree_path: changed.worktree.display().to_string(),
                work_worktree: changed
                    .work_worktree
                    .map(|worktree| worktree.display().to_string()),
            },
            SessionEvent::ProviderSessionBound(bound) => Self::ProviderSessionBound {
                session_id: bound.session_id.to_string(),
                provider_session_id: bound.provider_session_id.as_str().to_owned(),
            },
            SessionEvent::AttentionRequested(_)
            | SessionEvent::LocationChanged(_)
            | SessionEvent::SetsChanged(_) => return None,
        })
    }
}
