use std::fmt;

use crate::domain::types::run_error::RunError;

/// What identifies a run configuration in its project: `user:<uuid>` for one the user wrote,
/// `<kind>:<name>` for a detected one (`package:dev`, `cargo:app/server`, `make:serve`,
/// `compose:compose.yaml`). A saved change of a detected configuration keeps its key, so it
/// stands for it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RunConfigurationKey(String);

impl RunConfigurationKey {
    pub const MAX_LEN: usize = 200;
    const USER_PREFIX: &'static str = "user:";

    /// A new key for a configuration the user writes.
    pub fn new_user_defined() -> Self {
        Self(format!(
            "{}{}",
            Self::USER_PREFIX,
            shared::Id::<Self>::new()
        ))
    }

    /// 1–200 characters, no whitespace or control characters.
    pub fn parse(text: &str) -> Result<Self, RunError> {
        if Self::accepts(&[text]) {
            Ok(Self(text.to_owned()))
        } else {
            Err(RunError::InvalidId(text.to_owned()))
        }
    }

    /// Whether `parts`, joined, are a key. Asked before joining them: a repository's names may
    /// be very long, and no more of them than a key has is read.
    pub fn accepts(parts: &[&str]) -> bool {
        let mut length = 0;
        for c in parts.iter().flat_map(|part| part.chars()) {
            length += 1;
            if length > Self::MAX_LEN || c.is_whitespace() || c.is_control() {
                return false;
            }
        }
        length > 0
    }

    pub fn is_user_defined(&self) -> bool {
        self.0.starts_with(Self::USER_PREFIX)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RunConfigurationKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_user_defined_key_says_so() {
        let key = RunConfigurationKey::new_user_defined();
        assert!(key.is_user_defined());
        assert_eq!(RunConfigurationKey::parse(key.as_str()).ok(), Some(key));
        assert!(
            !RunConfigurationKey::parse("package:dev")
                .unwrap()
                .is_user_defined()
        );
    }

    #[test]
    fn keys_have_no_spaces_and_a_bounded_length() {
        assert!(RunConfigurationKey::parse("").is_err());
        assert!(RunConfigurationKey::parse("package:my dev").is_err());
        assert!(RunConfigurationKey::parse("a\nb").is_err());
        assert!(RunConfigurationKey::parse(&"k".repeat(201)).is_err());
        assert!(RunConfigurationKey::parse(&"k".repeat(200)).is_ok());
        assert!(RunConfigurationKey::parse("package:dev:web").is_ok());
    }

    #[test]
    fn the_parts_of_a_key_are_checked_as_the_key() {
        assert!(RunConfigurationKey::accepts(&["package:", "dev"]));
        assert!(!RunConfigurationKey::accepts(&["", ""]));
        assert!(!RunConfigurationKey::accepts(&["package:", "my dev"]));
        assert!(RunConfigurationKey::accepts(&["k", &"k".repeat(199)]));
        assert!(!RunConfigurationKey::accepts(&["k", &"k".repeat(200)]));
    }
}
