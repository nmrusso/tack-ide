use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::domain::model::hex_color::HexColor;
use crate::domain::model::terminal_theme::TerminalTheme;
use crate::domain::types::settings_error::SettingsError;

/// The terminal's colors for the UI. Colors are `#rrggbb` (or `#rrggbbaa`); `null` means the
/// app's own color. `palette` maps an ANSI index (0–15 the usual colors, 16–255 the extended
/// ones) to its color.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TerminalThemeView {
    pub name: String,
    pub background: Option<String>,
    pub foreground: Option<String>,
    pub cursor: Option<String>,
    pub cursor_accent: Option<String>,
    pub selection_background: Option<String>,
    pub selection_foreground: Option<String>,
    pub palette: BTreeMap<u8, String>,
}

impl From<&TerminalTheme> for TerminalThemeView {
    fn from(theme: &TerminalTheme) -> Self {
        let color = |color: &Option<HexColor>| color.as_ref().map(ToString::to_string);
        Self {
            name: theme.name.clone(),
            background: color(&theme.background),
            foreground: color(&theme.foreground),
            cursor: color(&theme.cursor),
            cursor_accent: color(&theme.cursor_accent),
            selection_background: color(&theme.selection_background),
            selection_foreground: color(&theme.selection_foreground),
            palette: theme
                .palette
                .iter()
                .map(|(index, color)| (*index, color.to_string()))
                .collect(),
        }
    }
}

impl TerminalThemeView {
    /// The theme it describes; every color checked.
    pub(crate) fn to_theme(&self) -> Result<TerminalTheme, SettingsError> {
        let color = |field: &str, text: &Option<String>| {
            text.as_deref()
                .map(|text| {
                    HexColor::parse(text).map_err(|reason| {
                        SettingsError::invalid_input(format!("terminal.theme.{field}"), reason)
                    })
                })
                .transpose()
        };
        let palette = self
            .palette
            .iter()
            .map(|(index, text)| {
                HexColor::parse(text)
                    .map(|color| (*index, color))
                    .map_err(|reason| {
                        SettingsError::invalid_input(
                            format!("terminal.theme.palette.{index}"),
                            reason,
                        )
                    })
            })
            .collect::<Result<_, _>>()?;
        TerminalTheme {
            name: self.name.clone(),
            background: color("background", &self.background)?,
            foreground: color("foreground", &self.foreground)?,
            cursor: color("cursor", &self.cursor)?,
            cursor_accent: color("cursorAccent", &self.cursor_accent)?,
            selection_background: color("selectionBackground", &self.selection_background)?,
            selection_foreground: color("selectionForeground", &self.selection_foreground)?,
            palette,
        }
        .validated()
    }
}
