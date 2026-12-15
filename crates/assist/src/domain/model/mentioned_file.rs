/// A file the user mentioned (`@path`), given to the agent as context: its path as mentioned
/// (relative to the root) and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MentionedFile {
    pub path: String,
    pub content: String,
}
