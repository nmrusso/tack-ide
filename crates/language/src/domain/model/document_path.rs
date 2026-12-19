use std::fmt;
use std::path::{Path, PathBuf};

use crate::domain::types::language_error::LanguageError;

/// The absolute path of a document the editor has open on a language server.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocumentPath(PathBuf);

impl DocumentPath {
    pub fn new(path: impl Into<PathBuf>) -> Result<Self, LanguageError> {
        let path = path.into();
        if path.is_absolute() {
            Ok(Self(path))
        } else {
            Err(LanguageError::RelativeDocument(path.display().to_string()))
        }
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

impl fmt::Display for DocumentPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.display().fmt(formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_an_absolute_path() {
        let main = test_support::abs("/work/repo/src/main.rs");
        let path = DocumentPath::new(&main).expect("absolute");
        assert_eq!(path.as_path(), Path::new(&main));
        assert_eq!(path.to_string(), main);
    }

    #[test]
    fn rejects_a_relative_or_empty_path() {
        assert_eq!(
            DocumentPath::new("src/main.rs"),
            Err(LanguageError::RelativeDocument("src/main.rs".to_owned()))
        );
        assert!(DocumentPath::new("").is_err());
    }
}
