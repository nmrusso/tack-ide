use std::fmt;

use crate::domain::types::session_error::SessionError;

/// The name the user gives a session: trimmed, 1 to `MAX_CHARS` characters.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SessionName(String);

impl SessionName {
    /// Longest accepted name, in characters (not bytes).
    pub const MAX_CHARS: usize = 60;

    /// Checks `raw` against the rules above.
    ///
    /// # Errors
    ///
    /// `EmptyName` when nothing is left once trimmed, `NameTooLong` past `MAX_CHARS`.
    pub fn new(raw: &str) -> Result<Self, SessionError> {
        let name = raw.trim();
        if name.is_empty() {
            return Err(SessionError::EmptyName);
        }
        if name.chars().count() > Self::MAX_CHARS {
            return Err(SessionError::NameTooLong {
                max: Self::MAX_CHARS,
            });
        }
        Ok(Self(name.to_owned()))
    }

    /// A default name built by `default_session_name` (a provider label and a number: always
    /// within the rules).
    pub(crate) fn default_name(name: String) -> Self {
        Self(name)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SessionName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_trimmed() {
        let name = SessionName::new("  Fix login  ").expect("valid");
        assert_eq!(name.as_str(), "Fix login");
    }

    #[test]
    fn an_empty_or_blank_name_is_rejected() {
        assert_eq!(SessionName::new(""), Err(SessionError::EmptyName));
        assert_eq!(SessionName::new(" \t\n "), Err(SessionError::EmptyName));
    }

    #[test]
    fn sixty_characters_is_the_limit() {
        let longest = "a".repeat(SessionName::MAX_CHARS);
        assert!(SessionName::new(&longest).is_ok());
        assert_eq!(
            SessionName::new(&format!("{longest}b")),
            Err(SessionError::NameTooLong { max: 60 })
        );
    }

    #[test]
    fn the_limit_counts_characters_not_bytes() {
        let accented = "á".repeat(SessionName::MAX_CHARS);
        assert!(SessionName::new(&accented).is_ok());
    }

    #[test]
    fn surrounding_spaces_do_not_count_toward_the_limit() {
        let padded = format!("  {}  ", "a".repeat(SessionName::MAX_CHARS));
        assert!(SessionName::new(&padded).is_ok());
    }
}
