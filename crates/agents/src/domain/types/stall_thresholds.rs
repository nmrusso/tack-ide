use std::time::Duration;

/// When a subagent is flagged (TECHNICAL.md §3.5 Agents, stall detection):
///
/// - `tool_after` (N): one tool running longer than this → `Stalled`.
/// - `silent_after` (M): no tool running, and no hook nor transcript write for longer than
///   this → `Silent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StallThresholds {
    pub tool_after: Duration,
    pub silent_after: Duration,
}

impl StallThresholds {
    /// N = 5 min, M = 3 min.
    pub const DEFAULT: Self = Self {
        tool_after: Duration::from_secs(5 * 60),
        silent_after: Duration::from_secs(3 * 60),
    };
}

impl Default for StallThresholds {
    fn default() -> Self {
        Self::DEFAULT
    }
}
