use serde::Deserialize;

use crate::application::mappers::snapshot_area_view::SnapshotAreaView;

/// Save a PNG of a preview (what it shows, the whole page, or a region) under the app's data
/// folder.
#[derive(Debug, Clone, PartialEq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CapturePreviewCommand {
    pub preview_id: String,
    pub area: SnapshotAreaView,
}
