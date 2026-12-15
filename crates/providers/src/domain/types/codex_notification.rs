/// What a Codex `notify` call reported, by its `type`.
///
/// Codex 0.169.0 sends only `agent-turn-complete` (see
/// `crates/providers/tests/fixtures/codex-0.169.0/`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodexNotification {
    /// The agent finished its turn and waits for the user.
    AgentTurnComplete {
        last_assistant_message: Option<String>,
    },
    /// A type this version of the app does not know (a newer Codex).
    Other { notification_type: String },
}
