use serde::Deserialize;

use crate::application::mappers::settings_section_view::SettingsSectionView;

/// Put one Settings page back to its defaults (General includes the UI language; Keyboard drops
/// every shortcut override).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResetSettingsCommand {
    pub section: SettingsSectionView,
}
