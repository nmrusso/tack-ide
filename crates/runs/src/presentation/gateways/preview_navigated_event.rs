use serde::Serialize;

use crate::domain::events::preview_navigated::PreviewNavigated;

/// A preview's page changed (`preview-navigated`): keep its URL bar, title and back/forward
/// buttons in sync.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "preview-navigated")]
pub struct PreviewNavigatedEvent {
    pub preview_id: String,
    pub url: String,
    pub title: Option<String>,
    pub can_go_back: bool,
    pub can_go_forward: bool,
}

impl From<&PreviewNavigated> for PreviewNavigatedEvent {
    fn from(event: &PreviewNavigated) -> Self {
        Self {
            preview_id: event.preview_id.to_string(),
            url: event.url.clone(),
            title: event.title.clone(),
            can_go_back: event.can_go_back,
            can_go_forward: event.can_go_forward,
        }
    }
}
