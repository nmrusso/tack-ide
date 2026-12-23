use crate::domain::types::conversation_presence::ConversationPresence;

/// Port: whether Claude has the conversation of a session id (TECHNICAL.md §3.5 Provider). Claude
/// writes it with its first message, so a session nobody wrote to has none and `--resume` refuses
/// its id.
pub trait ClaudeConversationLocator: Send + Sync {
    /// `Missing` only when every place it could be in was looked at; `Unknown` for an id that is
    /// not a UUID.
    fn presence(&self, session_id: &str) -> ConversationPresence;
}
