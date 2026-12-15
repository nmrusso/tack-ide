use std::fmt;

use crate::domain::model::session_name::SessionName;
use crate::domain::types::session_error::SessionError;

/// The name the user gives a session set: trimmed, 1 to `MAX_CHARS` characters. Names may
/// repeat (a set is told apart by its id and saved date).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SessionSetName(String);

impl SessionSetName {
    /// Longest accepted name, in characters (not bytes).
    pub const MAX_CHARS: usize = 60;

    pub fn new(raw: &str) -> Result<Self, SessionError> {
        let name = raw.trim();
        if name.is_empty() {
            return Err(SessionError::EmptySessionSetName);
        }
        if name.chars().count() > Self::MAX_CHARS {
            return Err(SessionError::SessionSetNameTooLong {
                max: Self::MAX_CHARS,
            });
        }
        Ok(Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A session saved for later keeps its name: both names follow the same rules.
impl From<&SessionName> for SessionSetName {
    fn from(name: &SessionName) -> Self {
        Self(name.as_str().to_owned())
    }
}

impl fmt::Display for SessionSetName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_trimmed() {
        let name = SessionSetName::new("  Billing work  ").expect("valid");
        assert_eq!(name.as_str(), "Billing work");
    }

    #[test]
    fn an_empty_or_blank_name_is_rejected() {
        assert_eq!(
            SessionSetName::new(" \t "),
            Err(SessionError::EmptySessionSetName)
        );
    }

    #[test]
    fn sixty_characters_is_the_limit() {
        let longest = "é".repeat(SessionSetName::MAX_CHARS);
        assert!(SessionSetName::new(&longest).is_ok());
        assert_eq!(
            SessionSetName::new(&format!("{longest}x")),
            Err(SessionError::SessionSetNameTooLong { max: 60 })
        );
    }
}
