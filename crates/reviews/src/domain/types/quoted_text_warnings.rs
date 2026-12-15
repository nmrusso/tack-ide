use std::collections::BTreeSet;

/// What the text a review quotes (commented lines, file names, a subagent's type and
/// description) holds that its reader may miss, or that the agent's CLI may read as the user's
/// own prompt syntax.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuotedTextWarnings {
    /// The `@path`-like references, on one line each (hidden characters written as escapes).
    pub path_references: BTreeSet<String>,
    /// The characters that do not show: bidirectional, zero-width, tags…
    pub invisible_characters: BTreeSet<char>,
}
