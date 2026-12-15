use serde::Serialize;

use crate::domain::types::quoted_text_warnings::QuotedTextWarnings;

/// What to warn about in the text a review quotes (commented lines, file names, a subagent's
/// type and description); both empty: nothing. The message carries the commented lines as they
/// are either way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct QuotedTextWarningsView {
    /// Its `@path`-like references (`@~/notes/a.md`), each once: the agent's CLI may read them
    /// as if the user had typed them. Hidden characters in them are written as escapes.
    pub path_references: Vec<String>,
    /// The code points of its characters that do not show (bidirectional, zero-width, tags),
    /// each once, as `U+202E`.
    pub invisible_characters: Vec<String>,
}

impl From<&QuotedTextWarnings> for QuotedTextWarningsView {
    fn from(warnings: &QuotedTextWarnings) -> Self {
        Self {
            path_references: warnings.path_references.iter().cloned().collect(),
            invisible_characters: warnings
                .invisible_characters
                .iter()
                .map(|character| format!("U+{:04X}", u32::from(*character)))
                .collect(),
        }
    }
}
