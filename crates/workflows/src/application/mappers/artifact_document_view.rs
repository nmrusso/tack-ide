use serde::Serialize;

/// A document's text, to render as Markdown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactDocumentView {
    pub path: String,
    pub content: String,
}
