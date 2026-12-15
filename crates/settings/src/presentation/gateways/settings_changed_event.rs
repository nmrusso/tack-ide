use serde::Serialize;

use crate::application::mappers::app_settings_view::AppSettingsView;
use crate::domain::events::settings_changed::SettingsChanged;

/// `SettingsChanged` as a typed Tauri event (`settings-changed`): every setting as saved now
/// (terminals apply the new appearance live, the shortcut registry its overrides).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "settings-changed")]
pub struct SettingsChangedEvent {
    pub settings: AppSettingsView,
}

impl From<&SettingsChanged> for SettingsChangedEvent {
    fn from(event: &SettingsChanged) -> Self {
        Self {
            settings: AppSettingsView::from(&event.settings),
        }
    }
}
