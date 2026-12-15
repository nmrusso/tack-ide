use serde::Serialize;

use crate::application::mappers::preview_pick_view::PreviewPickView;
use crate::domain::events::preview_picked::PreviewPicked;

/// Something was marked in a preview (`preview-picked`); the picking ended. `snapshotPath` is
/// the PNG the app saved of the mark (`null` for a cancel or when it could not capture): make
/// it an annotation.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "preview-picked")]
pub struct PreviewPickedEvent {
    pub preview_id: String,
    pub pick: PreviewPickView,
    pub snapshot_path: Option<String>,
}

impl From<&PreviewPicked> for PreviewPickedEvent {
    fn from(event: &PreviewPicked) -> Self {
        Self {
            preview_id: event.preview_id.to_string(),
            pick: (&event.pick).into(),
            snapshot_path: event
                .snapshot
                .as_ref()
                .map(|path| path.display().to_string()),
        }
    }
}
