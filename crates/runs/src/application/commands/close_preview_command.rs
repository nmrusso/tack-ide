use serde::Deserialize;

/// Close a preview (its page goes away; its profile stays).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ClosePreviewCommand {
    pub preview_id: String,
}
