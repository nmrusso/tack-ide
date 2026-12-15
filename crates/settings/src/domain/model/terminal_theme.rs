use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::domain::model::hex_color::HexColor;
use crate::domain::model::setting_text::setting_text;
use crate::domain::types::settings_error::SettingsError;

/// The terminal's colors. A color left unset is the app's own (its dark theme); `palette` sets
/// ANSI colors by index (0–15 the usual ones, 16–255 the extended ones).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TerminalTheme {
    /// What the user calls it (`default`, `Dracula`…).
    pub name: String,
    pub background: Option<HexColor>,
    pub foreground: Option<HexColor>,
    pub cursor: Option<HexColor>,
    /// The text under a block cursor.
    pub cursor_accent: Option<HexColor>,
    pub selection_background: Option<HexColor>,
    pub selection_foreground: Option<HexColor>,
    pub palette: BTreeMap<u8, HexColor>,
}

impl TerminalTheme {
    pub const DEFAULT_NAME: &'static str = "default";
    const MAX_NAME: usize = 128;

    pub fn validated(mut self) -> Result<Self, SettingsError> {
        self.name = setting_text("terminal.theme.name", &self.name, Self::MAX_NAME)?;
        Ok(self)
    }
}

impl Default for TerminalTheme {
    fn default() -> Self {
        Self {
            name: Self::DEFAULT_NAME.to_owned(),
            background: None,
            foreground: None,
            cursor: None,
            cursor_accent: None,
            selection_background: None,
            selection_foreground: None,
            palette: BTreeMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn named(name: &str) -> TerminalTheme {
        TerminalTheme {
            name: name.to_owned(),
            ..TerminalTheme::default()
        }
    }

    #[test]
    fn the_default_theme_has_no_colors_of_its_own() {
        let theme = TerminalTheme::default();
        assert_eq!(theme.name, "default");
        assert_eq!(theme.background, None);
        assert_eq!(theme.foreground, None);
        assert!(theme.palette.is_empty());
    }

    #[test]
    fn a_theme_needs_a_name() {
        assert!(named("  ").validated().is_err());
        assert_eq!(
            named(" Dracula ").validated().map(|theme| theme.name),
            Ok("Dracula".to_owned())
        );
    }

    #[test]
    fn its_stored_shape_is_camel_case_with_the_palette_by_index() {
        let mut theme = named("x");
        theme.background = HexColor::parse("#000000").ok();
        theme
            .palette
            .insert(1, HexColor::parse("#ff0000").expect("color"));

        let value = serde_json::to_value(&theme).expect("json");

        assert_eq!(value["background"], json!("#000000"));
        assert_eq!(value["selectionBackground"], json!(null));
        assert_eq!(value["palette"], json!({ "1": "#ff0000" }));
        assert_eq!(
            serde_json::from_value::<TerminalTheme>(value).expect("back"),
            theme
        );
    }
}
