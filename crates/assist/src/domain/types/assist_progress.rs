use crate::domain::model::assist_outcome::AssistOutcome;
use crate::domain::types::assist_failure::AssistFailure;

/// One step of a running request, in order; `Done` or `Failed` is always the last one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssistProgress {
    /// More of the agent's text, as it streams (appended to what came before).
    Text(String),
    /// The agent uses a tool (`Read`, `Grep`, a shell command for Codex) on `target` (a path, a
    /// pattern, a command) when it says which.
    Tool {
        tool: String,
        target: Option<String>,
    },
    /// The result.
    Done(AssistOutcome),
    /// It ended without a result.
    Failed(AssistFailure),
}

impl AssistProgress {
    /// The last step of a request.
    pub fn is_final(&self) -> bool {
        matches!(self, Self::Done(_) | Self::Failed(_))
    }
}
