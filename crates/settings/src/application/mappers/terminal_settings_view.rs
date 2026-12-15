use serde::Serialize;

use crate::application::mappers::cursor_style_view::CursorStyleView;
use crate::application::mappers::terminal_theme_view::TerminalThemeView;
use crate::domain::model::terminal_settings::TerminalSettings;

/// How every terminal looks, for the UI (xterm's options): `fontFamily` is a CSS font-family
/// list, `fontSize` in CSS pixels, `scrollback` in lines.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TerminalSettingsView {
    pub font_family: String,
    /// Always finite (checked): a plain TS `number`.
    #[specta(type = specta_typescript::Number)]
    pub font_size: f64,
    pub theme: TerminalThemeView,
    pub cursor_style: CursorStyleView,
    pub cursor_blink: bool,
    pub scrollback: u32,
}

impl From<&TerminalSettings> for TerminalSettingsView {
    fn from(settings: &TerminalSettings) -> Self {
        Self {
            font_family: settings.font_family.clone(),
            font_size: settings.font_size,
            theme: TerminalThemeView::from(&settings.theme),
            cursor_style: settings.cursor_style.into(),
            cursor_blink: settings.cursor_blink,
            scrollback: settings.scrollback,
        }
    }
}
