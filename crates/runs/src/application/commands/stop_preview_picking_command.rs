use serde::Deserialize;

/// Back to navigation in a preview (Esc while the app has the keyboard).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StopPreviewPickingCommand {
    pub preview_id: String,
}
