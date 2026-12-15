use serde::Deserialize;

/// The text of a document inside a working tree, to render.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadArtifactDocumentQuery {
    pub root: String,
    /// Relative to `root`; it may not leave it.
    pub path: String,
}
