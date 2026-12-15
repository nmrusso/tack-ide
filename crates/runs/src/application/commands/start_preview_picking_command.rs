use serde::Deserialize;

use crate::application::mappers::pick_mode_view::PickModeView;

/// Turn on Element or Capture mode in a preview; each mark arrives as `preview-picked` (Esc in
/// the page cancels).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StartPreviewPickingCommand {
    pub preview_id: String,
    pub mode: PickModeView,
}
