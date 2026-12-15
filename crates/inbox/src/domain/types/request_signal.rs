use crate::domain::types::finished_tool_call::FinishedToolCall;

/// Something that happened in a session and may settle its pending requests (answered
/// elsewhere, or no longer asked).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestSignal {
    /// A tool call finished: the request for it was answered (in the terminal, or by the app).
    ToolFinished(FinishedToolCall),
    /// An agent (`None`: the main one) started a tool call: what it asked in the terminal only has
    /// its answer. Says nothing of a request whose hook waits (calls can run side by side).
    ToolStarted { agent_id: Option<String> },
    /// The main agent ended its turn (`Stop`). A background subagent may still be waiting.
    TurnEnded,
    /// That subagent ended (`SubagentStop`).
    SubagentStopped { agent_id: String },
    /// The session's CLI ended (`SessionEnd`).
    SessionEnded,
    /// The session no longer waits for the user (its status left `Waiting`).
    StoppedWaiting,
}
