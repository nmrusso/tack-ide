use serde::Deserialize;

use crate::application::mappers::preview_rect_view::PreviewRectView;

/// Move a preview to its slot's rect (on every `ResizeObserver` callback and pane change).
#[derive(Debug, Clone, PartialEq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetPreviewBoundsCommand {
    pub preview_id: String,
    pub bounds: PreviewRectView,
}
