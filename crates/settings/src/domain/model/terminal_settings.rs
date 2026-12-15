use serde::{Deserialize, Serialize};

use crate::domain::model::setting_text::setting_text;
use crate::domain::model::stored_section::StoredSection;
use crate::domain::model::terminal_theme::TerminalTheme;
use crate::domain::types::cursor_style::CursorStyle;
use crate::domain::types::settings_error::SettingsError;

/// How every terminal looks (TECHNICAL.md R5): font, colors, cursor and scrollback. Stored under
/// `terminal`, shape 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TerminalSettings {
    /// A CSS font-family list (`"JetBrains Mono", monospace`).
    pub font_family: String,
    /// In CSS pixels.
    pub font_size: f64,
    pub theme: TerminalTheme,
    pub cursor_style: CursorStyle,
    pub cursor_blink: bool,
    /// Lines kept above the screen.
    pub scrollback: u32,
}

impl TerminalSettings {
    pub const DEFAULT_FONT_FAMILY: &'static str = "\"JetBrains Mono\", \"Fira Code\", \"Cascadia Code\", \"Source Code Pro\", \"Ubuntu Mono\", \"DejaVu Sans Mono\", Menlo, Consolas, monospace";
    pub const DEFAULT_FONT_SIZE: f64 = 13.0;
    pub const MIN_FONT_SIZE: f64 = 6.0;
    pub const MAX_FONT_SIZE: f64 = 72.0;
    pub const DEFAULT_SCROLLBACK: u32 = 10_000;
    pub const MAX_SCROLLBACK: u32 = 100_000;
    const MAX_FONT_FAMILY: usize = 512;

    /// Whether `size` is a font size the terminal accepts.
    pub fn accepts_font_size(size: f64) -> bool {
        size.is_finite() && (Self::MIN_FONT_SIZE..=Self::MAX_FONT_SIZE).contains(&size)
    }
}

impl Default for TerminalSettings {
    fn default() -> Self {
        Self {
            font_family: Self::DEFAULT_FONT_FAMILY.to_owned(),
            font_size: Self::DEFAULT_FONT_SIZE,
            theme: TerminalTheme::default(),
            cursor_style: CursorStyle::default(),
            cursor_blink: true,
            scrollback: Self::DEFAULT_SCROLLBACK,
        }
    }
}

impl StoredSection for TerminalSettings {
    const KEY: &'static str = "terminal";

    fn validated(mut self) -> Result<Self, SettingsError> {
        self.font_family = setting_text(
            "terminal.fontFamily",
            &self.font_family,
            Self::MAX_FONT_FAMILY,
        )?;
        if !Self::accepts_font_size(self.font_size) {
            return Err(SettingsError::invalid_input(
                "terminal.fontSize",
                format!(
                    "must be between {} and {}",
                    Self::MIN_FONT_SIZE,
                    Self::MAX_FONT_SIZE
                ),
            ));
        }
        if self.scrollback > Self::MAX_SCROLLBACK {
            return Err(SettingsError::invalid_input(
                "terminal.scrollback",
                format!("must be at most {}", Self::MAX_SCROLLBACK),
            ));
        }
        self.theme = self.theme.validated()?;
        Ok(self)
    }
}

#[cfg(test)]
#[expect(
    clippy::float_cmp,
    reason = "the asserted numbers are parsed or copied exactly, never computed"
)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn defaults_are_what_the_terminal_used_before_settings() {
        let settings = TerminalSettings::default();
        assert_eq!(settings.font_size, 13.0);
        assert_eq!(settings.scrollback, 10_000);
        assert!(settings.cursor_blink);
        assert_eq!(settings.cursor_style, CursorStyle::Block);
        assert!(settings.font_family.ends_with("monospace"));
        assert_eq!(settings.clone().validated(), Ok(settings));
    }

    #[test]
    fn font_size_and_scrollback_have_limits() {
        let with_size = |size| TerminalSettings {
            font_size: size,
            ..TerminalSettings::default()
        };
        assert!(with_size(5.5).validated().is_err());
        assert!(with_size(72.5).validated().is_err());
        assert!(with_size(f64::NAN).validated().is_err());
        assert!(with_size(13.5).validated().is_ok());
        let long = TerminalSettings {
            scrollback: 100_001,
            ..TerminalSettings::default()
        };
        assert!(matches!(
            long.validated(),
            Err(SettingsError::InvalidInput { field, .. }) if field == "terminal.scrollback"
        ));
    }

    #[test]
    fn the_font_family_is_trimmed_and_required() {
        let with_family = |family: &str| TerminalSettings {
            font_family: family.to_owned(),
            ..TerminalSettings::default()
        };
        assert!(with_family("").validated().is_err());
        assert_eq!(
            with_family(" Iosevka ").validated().map(|s| s.font_family),
            Ok("Iosevka".to_owned())
        );
    }

    #[test]
    fn a_stored_value_missing_fields_reads_them_as_defaults() {
        let read = TerminalSettings::from_value(json!({ "fontSize": 15 })).expect("read");
        assert_eq!(read.font_size, 15.0);
        assert_eq!(read.scrollback, 10_000);
    }

    #[test]
    fn a_stored_value_that_breaks_a_rule_is_invalid() {
        assert!(matches!(
            TerminalSettings::from_value(json!({ "fontSize": 500 })),
            Err(SettingsError::InvalidValue { key, .. }) if key == "terminal"
        ));
        assert!(TerminalSettings::from_value(json!("nope")).is_err());
    }

    #[test]
    fn it_round_trips_through_its_stored_value_at_shape_one() {
        let settings = TerminalSettings {
            font_size: 14.5,
            cursor_style: CursorStyle::Bar,
            ..TerminalSettings::default()
        };
        assert_eq!(
            TerminalSettings::from_value(settings.to_value()),
            Ok(settings)
        );
        assert_eq!(TerminalSettings::definition().key(), "terminal");
        assert_eq!(TerminalSettings::definition().schema_version(), 1);
    }
}
