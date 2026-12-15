use serde::Deserialize;

use crate::application::mappers::preview_rect_view::PreviewRectView;

/// What part of a preview to capture.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, specta::Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SnapshotAreaView {
    /// What it shows now.
    Visible,
    /// The whole page.
    FullPage,
    /// A rectangle of what it shows, in CSS pixels of the page (an element's rect).
    Region { rect: PreviewRectView },
}
