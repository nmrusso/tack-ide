use serde::Serialize;

use crate::application::mappers::agent_run_view::AgentRunView;
use crate::domain::events::agent_event::AgentEvent;

/// Every change of a subagent, as one typed Tauri event (`agents-changed`), in the order the
/// changes happened: `{ change: "started" | "updated" | "waiting" | "stalled" | "finished" |
/// "dismissed", sessionId, run }`
/// where `run` is the subagent after the change (the UI replaces it by `run.id`, or drops it
/// when `dismissed`).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "agents-changed")]
pub struct AgentsChangedEvent {
    pub change: AgentChangeKind,
    pub session_id: String,
    pub run: AgentRunView,
}

/// What happened to the subagent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum AgentChangeKind {
    /// It started, or works again after it ended (listed again if it was cleared).
    Started,
    /// It started or finished a tool, or runs again after a wait, a stall or a silence.
    Updated,
    /// It started to wait for the user's answer (`run.status` says since when).
    Waiting,
    /// It was flagged: stalled on a tool or silent (`run.status` says which).
    Stalled,
    /// It ended: done or failed (`run.status` says which).
    Finished,
    /// The user cleared it: it is no longer listed.
    Dismissed,
}

impl From<&AgentEvent> for AgentsChangedEvent {
    fn from(event: &AgentEvent) -> Self {
        let change = match event {
            AgentEvent::Started(_) => AgentChangeKind::Started,
            AgentEvent::Updated(_) => AgentChangeKind::Updated,
            AgentEvent::Waiting(_) => AgentChangeKind::Waiting,
            AgentEvent::Stalled(_) => AgentChangeKind::Stalled,
            AgentEvent::Finished(_) => AgentChangeKind::Finished,
            AgentEvent::Dismissed(_) => AgentChangeKind::Dismissed,
        };
        Self {
            change,
            session_id: event.run().session_id().to_string(),
            run: AgentRunView::from(event.run()),
        }
    }
}
