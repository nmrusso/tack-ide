use serde::Deserialize;

/// Show or hide a preview (another context or pane is shown; a hidden one keeps its page).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetPreviewVisibleCommand {
    pub preview_id: String,
    pub visible: bool,
}
