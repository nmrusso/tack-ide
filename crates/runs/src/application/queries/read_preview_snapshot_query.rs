use serde::Deserialize;

/// A snapshot the app saved, as a `data:image/png;base64,…` URL (for a thumbnail).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadPreviewSnapshotQuery {
    pub path: String,
}
