use serde::Deserialize;

use crate::application::mappers::cursor_style_view::CursorStyleView;
use crate::application::mappers::terminal_theme_view::TerminalThemeView;

/// Changes to Settings → Terminal; a field left out stays as it is (`theme` replaces the whole
/// theme).
#[derive(Debug, Clone, Default, PartialEq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TerminalSettingsPatch {
    #[serde(default)]
    #[specta(optional)]
    pub font_family: Option<String>,
    #[serde(default)]
    #[specta(optional)]
    pub font_size: Option<f64>,
    #[serde(default)]
    #[specta(optional)]
    pub theme: Option<TerminalThemeView>,
    #[serde(default)]
    #[specta(optional)]
    pub cursor_style: Option<CursorStyleView>,
    #[serde(default)]
    #[specta(optional)]
    pub cursor_blink: Option<bool>,
    #[serde(default)]
    #[specta(optional)]
    pub scrollback: Option<u32>,
}
