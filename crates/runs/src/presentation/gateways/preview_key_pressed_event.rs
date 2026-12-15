use serde::Serialize;

use crate::domain::events::preview_key_pressed::PreviewKeyPressed;

/// An app shortcut pressed while a preview had the keyboard (`preview-key-pressed`): run it as
/// if the app had the focus (`key` as `KeyboardEvent.key`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "preview-key-pressed")]
pub struct PreviewKeyPressedEvent {
    pub preview_id: String,
    pub key: String,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

impl From<&PreviewKeyPressed> for PreviewKeyPressedEvent {
    fn from(event: &PreviewKeyPressed) -> Self {
        Self {
            preview_id: event.preview_id.to_string(),
            key: event.key.key.clone(),
            ctrl: event.key.ctrl,
            shift: event.key.shift,
            alt: event.key.alt,
            meta: event.key.meta,
        }
    }
}
