use serde::Serialize;

use crate::domain::types::document_kind::DocumentKind;

/// How a document is shown: `"image"`, `"markdown"`, `"table"` (csv, tsv), `"text"`, or
/// `"system"` (only the system can open it: PDF, office, HTML…).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum DocumentKindView {
    Image,
    Markdown,
    Table,
    Text,
    System,
}

impl From<DocumentKind> for DocumentKindView {
    fn from(kind: DocumentKind) -> Self {
        match kind {
            DocumentKind::Image => Self::Image,
            DocumentKind::Markdown => Self::Markdown,
            DocumentKind::Table => Self::Table,
            DocumentKind::Text => Self::Text,
            DocumentKind::System => Self::System,
        }
    }
}
