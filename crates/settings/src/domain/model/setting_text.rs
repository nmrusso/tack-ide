use crate::domain::types::settings_error::SettingsError;

/// A line of text a setting holds (a font family, a shell, a command): trimmed, not empty, at
/// most `max` characters and without control characters (newlines, NUL…).
pub fn setting_text(field: &str, text: &str, max: usize) -> Result<String, SettingsError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(SettingsError::invalid_input(field, "must not be empty"));
    }
    if trimmed.chars().count() > max {
        return Err(SettingsError::invalid_input(
            field,
            format!("must be at most {max} characters"),
        ));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(SettingsError::invalid_input(
            field,
            "must not contain control characters",
        ));
    }
    Ok(trimmed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_trimmed_and_kept() {
        assert_eq!(setting_text("f", "  zsh ", 10), Ok("zsh".to_owned()));
    }

    #[test]
    fn empty_long_or_control_text_is_rejected() {
        assert!(setting_text("f", "   ", 10).is_err());
        assert!(setting_text("f", "abcdefghijk", 10).is_err());
        assert!(setting_text("f", "a\nb", 10).is_err());
        assert!(setting_text("f", "a\0b", 10).is_err());
    }
}
