use serde::{Deserialize, Serialize};

use crate::domain::types::settings_section::SettingsSection;

/// A Settings page for the UI: `"general"`, `"terminal"`, `"keyboard"`, `"languageServers"` or
/// `"assistant"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum SettingsSectionView {
    General,
    Terminal,
    Keyboard,
    LanguageServers,
    Assistant,
}

impl From<SettingsSectionView> for SettingsSection {
    fn from(section: SettingsSectionView) -> Self {
        match section {
            SettingsSectionView::General => Self::General,
            SettingsSectionView::Terminal => Self::Terminal,
            SettingsSectionView::Keyboard => Self::Keyboard,
            SettingsSectionView::LanguageServers => Self::LanguageServers,
            SettingsSectionView::Assistant => Self::Assistant,
        }
    }
}
