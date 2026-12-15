use std::fmt;

use crate::domain::types::language_error::LanguageError;

/// An LSP language identifier (`typescript`, `typescriptreact`, `rust`, `shellscript`…), as the
/// editor names a document's language. Trimmed and lowercased.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LanguageId(String);

impl LanguageId {
    const MAX_LEN: usize = 64;

    /// Reads an identifier, trimmed and lowercased.
    ///
    /// # Errors
    ///
    /// `InvalidLanguage` when the trimmed text is empty, too long or holds anything but ASCII
    /// letters, digits, `-`, `_` and `.`.
    pub fn new(text: &str) -> Result<Self, LanguageError> {
        let id = text.trim().to_ascii_lowercase();
        let valid = !id.is_empty()
            && id.len() <= Self::MAX_LEN
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        if valid {
            Ok(Self(id))
        } else {
            Err(LanguageError::InvalidLanguage(text.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for LanguageId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_trimmed_and_lowercased() {
        let id = LanguageId::new("  TypeScriptReact ").expect("valid");
        assert_eq!(id.as_str(), "typescriptreact");
    }

    #[test]
    fn accepts_digits_dashes_underscores_and_dots() {
        assert!(LanguageId::new("objective-c").is_ok());
        assert!(LanguageId::new("vue.html").is_ok());
        assert!(LanguageId::new("c_99").is_ok());
    }

    #[test]
    fn rejects_empty_spaced_or_too_long_ids() {
        assert_eq!(
            LanguageId::new("  "),
            Err(LanguageError::InvalidLanguage("  ".to_owned()))
        );
        assert!(LanguageId::new("type script").is_err());
        assert!(LanguageId::new("../rust").is_err());
        assert!(LanguageId::new(&"a".repeat(65)).is_err());
    }
}
