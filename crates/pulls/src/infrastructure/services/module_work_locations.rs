use agents::wiring::AgentHandlers;
use agents::{AgentStatusView, FindSessionAgentsQuery};
use sessions::ListOpenSessionsQuery;
use sessions::wiring::SessionHandlers;
use shared::SessionId;

use crate::application::ports::work_locations::WorkLocations;
use crate::domain::types::work_location::WorkLocation;
use crate::domain::types::work_state::WorkState;

/// `WorkLocations` on the Session and Agents modules, through their contracts (in memory): each
/// open session's worktree it works in (kept while its hooks report the main checkout, and
/// across restarts), else its active worktree, else its folder; each listed subagent's active
/// worktree, active until it ended.
pub(crate) struct ModuleWorkLocations {
    sessions: SessionHandlers,
    agents: AgentHandlers,
}

impl ModuleWorkLocations {
    pub(crate) fn new(sessions: SessionHandlers, agents: AgentHandlers) -> Self {
        Self { sessions, agents }
    }

    /// Where the subagents of the session `id` names work or worked, but the ones the user
    /// cleared (the open sessions' view carries the id as the UI gets it).
    fn subagent_locations(&self, id: &str) -> Vec<WorkLocation> {
        let session_id = match SessionId::parse(id) {
            Ok(session_id) => session_id,
            Err(error) => {
                tracing::warn!(
                    error = %shared::error_chain(&error),
                    id,
                    "an open session's id is malformed: its subagents' worktrees are not followed"
                );
                return Vec::new();
            }
        };
        self.agents
            .find_session_agents
            .handle(FindSessionAgentsQuery { session_id })
            .into_iter()
            .filter_map(|run| {
                Some(WorkLocation {
                    folder: run.active_worktree?.into(),
                    state: state_of(&run.status),
                })
            })
            .collect()
    }
}

/// Any state but the two a subagent ends in is active, the ones to come included.
fn state_of(status: &AgentStatusView) -> WorkState {
    match status {
        AgentStatusView::Done | AgentStatusView::Failed { .. } => WorkState::Finished,
        _ => WorkState::Active,
    }
}

impl WorkLocations for ModuleWorkLocations {
    fn locations(&self) -> Vec<WorkLocation> {
        let mut locations = Vec::new();
        for session in self
            .sessions
            .list_open_sessions
            .handle(ListOpenSessionsQuery {})
        {
            locations.extend(self.subagent_locations(&session.id));
            locations.push(WorkLocation::active(
                session
                    .work_worktree
                    .or(session.active_worktree)
                    .unwrap_or(session.cwd),
            ));
        }
        locations
    }
}
