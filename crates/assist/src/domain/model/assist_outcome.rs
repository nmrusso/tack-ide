/// The result of a request: code for the editor buffer (Edit: what replaces the selection, or
/// what is inserted at the cursor) or a Markdown answer (Ask).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssistOutcome {
    Replacement(String),
    Markdown(String),
}
