use serde::Serialize;

use crate::application::mappers::agent_status_view::AgentStatusView;
use crate::application::mappers::running_tool_view::RunningToolView;
use crate::domain::model::agent_run::AgentRun;
use crate::domain::types::agent_parent::AgentParent;

/// A subagent as the UI sees it. Times are ms since the Unix epoch.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AgentRunView {
    /// Claude's `agent_id`.
    pub id: String,
    pub session_id: String,
    /// The subagent that launched it; `null`: the session's main agent.
    pub parent_id: Option<String>,
    /// `general-purpose`, `Explore`…; `null` when unknown.
    pub agent_type: Option<String>,
    /// What it was asked to do (the `Agent` call's description); `null` when unknown.
    pub description: Option<String>,
    pub started_at: f64,
    pub finished_at: Option<f64>,
    /// The tool it is waiting on; `null` when none runs.
    pub current_tool: Option<RunningToolView>,
    pub tool_count: u32,
    /// Its last hook or transcript write.
    pub last_activity_at: f64,
    /// What it said last, once finished.
    pub last_message: Option<String>,
    /// Whether its transcript can be read (`read_agent_transcript`).
    pub has_transcript: bool,
    pub status: AgentStatusView,
    /// The worktree of its session's project its most recent tool call working in one did;
    /// `null` (or absent) until one did.
    #[specta(optional)]
    pub active_worktree: Option<String>,
}

impl From<&AgentRun> for AgentRunView {
    fn from(run: &AgentRun) -> Self {
        Self {
            id: run.id().to_string(),
            session_id: run.session_id().to_string(),
            parent_id: match run.parent() {
                AgentParent::Session => None,
                AgentParent::Agent(parent) => Some(parent.to_string()),
            },
            agent_type: run.agent_type().map(str::to_owned),
            description: run.description().map(str::to_owned),
            started_at: run.started_at().as_ui_millis(),
            finished_at: run.finished_at().map(shared::Timestamp::as_ui_millis),
            current_tool: run.current_tool().map(RunningToolView::from),
            tool_count: run.tool_count(),
            last_activity_at: run.last_activity_at().as_ui_millis(),
            last_message: run.last_message().map(str::to_owned),
            has_transcript: run.transcript().is_some(),
            status: run.status().into(),
            active_worktree: run
                .active_worktree()
                .map(|worktree| worktree.display().to_string()),
        }
    }
}
