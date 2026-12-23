/// Whether a CLI still has the conversation of a session (TECHNICAL.md §3.5 Provider, "A
/// conversation that does not exist").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConversationPresence {
    Exists,
    /// Looked for everywhere it could be, and not there: nothing was ever said in it, or the CLI
    /// deleted it.
    Missing,
    /// It could not be looked up.
    Unknown,
}
