use std::path::PathBuf;

use shared::Timestamp;

use crate::domain::types::report_order::ReportOrder;
use crate::domain::types::session_activity::SessionActivity;
use shared::SessionId;

/// A session's CLI reported `activity`, received by the app at `at`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportedActivity {
    pub session_id: SessionId,
    /// The CLI's own session id the report names (Claude's `session_id`, Codex's `thread-id`),
    /// when it names one.
    pub provider_session_id: Option<String>,
    /// The folder the CLI's main agent works in when it reported (every Claude hook and Codex
    /// `notify` carries it; it changes when the agent moves to a worktree), when the report
    /// names one. A hook fired inside a subagent names none: a subagent never moves the session.
    pub cwd: Option<PathBuf>,
    /// The main agent's tool the report is about (a Claude tool hook's or permission request's
    /// `tool_name`: `Bash`, `EnterWorktree`…), when it is about one: what moved it, if it moved.
    pub tool: Option<String>,
    pub at: Timestamp,
    /// When its hook fired, when the hook says (`tack-hook` stamps it).
    pub fired: Option<ReportOrder>,
    pub activity: SessionActivity,
}

impl ReportedActivity {
    /// Its place in time: when its hook fired, else when it was received.
    pub fn order(&self) -> ReportOrder {
        self.fired.unwrap_or_else(|| ReportOrder::at(self.at))
    }
}
