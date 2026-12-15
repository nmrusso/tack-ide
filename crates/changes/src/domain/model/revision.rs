use std::fmt;

use crate::domain::model::base_branch::BaseBranch;
use crate::domain::types::changes_error::ChangesError;

/// A git revision the user or the UI names (`HEAD`, a commit id, a branch, `HEAD~1`).
///
/// Never starts with `-` (it would be read as an option) and has no whitespace or `:` (no
/// `<rev>:<path>` expressions: the path is always passed apart).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Revision(String);

impl Revision {
    const MAX_LEN: usize = 255;

    /// Checks `revision` against the rules above.
    ///
    /// # Errors
    ///
    /// `InvalidRevision` when `revision` is empty, too long, starts with `-` or holds whitespace, a
    /// control character or `:`.
    pub fn new(revision: impl Into<String>) -> Result<Self, ChangesError> {
        let revision = revision.into();
        let valid = !revision.is_empty()
            && revision.len() <= Self::MAX_LEN
            && !revision.starts_with('-')
            && !revision
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || c == ':');
        if valid {
            Ok(Self(revision))
        } else {
            Err(ChangesError::InvalidRevision(revision))
        }
    }

    /// The commit checked out.
    pub fn head() -> Self {
        Self("HEAD".to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&BaseBranch> for Revision {
    fn from(branch: &BaseBranch) -> Self {
        // A valid branch name is a valid revision.
        Self(branch.as_str().to_owned())
    }
}

impl fmt::Display for Revision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_refs_ids_and_ancestry() {
        for revision in [
            "HEAD",
            "main",
            "HEAD~1",
            "a1b2c3d",
            "origin/main",
            "v1.0^{commit}",
        ] {
            assert!(Revision::new(revision).is_ok(), "{revision}");
        }
        assert_eq!(Revision::head().as_str(), "HEAD");
    }

    #[test]
    fn rejects_options_paths_and_whitespace() {
        for revision in ["", "-p", "--output=x", "HEAD:secret.txt", "a b", "a\nb"] {
            assert_eq!(
                Revision::new(revision),
                Err(ChangesError::InvalidRevision(revision.to_owned())),
                "{revision:?}"
            );
        }
    }
}
