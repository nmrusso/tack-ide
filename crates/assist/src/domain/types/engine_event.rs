use crate::domain::types::assist_failure::AssistFailure;

/// What an `AssistEngine` reports while it runs; `Finished` or `Failed` is always the last one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineEvent {
    /// More of the agent's text as it streams.
    Text(String),
    /// The agent uses a tool on `target` (a path, a pattern, a command), when it says which.
    Tool {
        tool: String,
        target: Option<String>,
    },
    /// The agent's final answer, raw (still to be parsed).
    Finished(String),
    /// The run ended without an answer.
    Failed(AssistFailure),
}

impl EngineEvent {
    /// The last event of a run.
    pub fn is_final(&self) -> bool {
        matches!(self, Self::Finished(_) | Self::Failed(_))
    }
}
