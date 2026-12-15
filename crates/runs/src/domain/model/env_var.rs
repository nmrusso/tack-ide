use crate::domain::types::run_error::RunError;

/// A variable set on a run's process: a shell-style name (`[A-Za-z_][A-Za-z0-9_]*`) and a value
/// without NUL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvVar {
    name: String,
    value: String,
}

impl EnvVar {
    pub const MAX_NAME_LEN: usize = 100;
    pub const MAX_VALUE_LEN: usize = 10_000;

    pub fn new(name: &str, value: &str) -> Result<Self, RunError> {
        let name = Self::valid_name(name)?;
        if value.contains('\0') || value.chars().count() > Self::MAX_VALUE_LEN {
            return Err(RunError::InvalidConfiguration(format!(
                "the value of `{name}` has a NUL or is longer than {} characters",
                Self::MAX_VALUE_LEN
            )));
        }
        Ok(Self {
            name,
            value: value.to_owned(),
        })
    }

    /// `name`, trimmed, when it is a valid variable name.
    pub fn valid_name(name: &str) -> Result<String, RunError> {
        let name = name.trim();
        let mut chars = name.chars();
        let valid = chars
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
            && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
            && name.len() <= Self::MAX_NAME_LEN;
        if valid {
            Ok(name.to_owned())
        } else {
            Err(RunError::InvalidConfiguration(format!(
                "`{name}` is not a variable name"
            )))
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_shell_variable_names() {
        assert!(EnvVar::new("PORT", "3000").is_ok());
        assert!(EnvVar::new("_x1", "").is_ok());
        assert_eq!(EnvVar::new(" NODE_ENV ", "dev").unwrap().name(), "NODE_ENV");
        assert!(EnvVar::new("1A", "x").is_err());
        assert!(EnvVar::new("A-B", "x").is_err());
        assert!(EnvVar::new("", "x").is_err());
        assert!(EnvVar::new("A", "a\0b").is_err());
    }
}
