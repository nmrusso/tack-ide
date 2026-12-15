use serde::Deserialize;

use crate::application::mappers::ui_language_view::UiLanguageView;

/// Change the UI language setting (`system` follows the OS locale).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetUiLanguageCommand {
    pub language: UiLanguageView,
}
