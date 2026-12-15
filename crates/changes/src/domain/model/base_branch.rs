use std::fmt;

use crate::domain::model::revision::Revision;
use crate::domain::types::changes_error::ChangesError;

/// The branch the "on the branch" group compares against (`main` unless the user sets another).
///
/// The name follows git's ref-name rules closely enough that it is never read as an option or a
/// revision expression.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BaseBranch(String);

impl BaseBranch {
    pub const DEFAULT: &'static str = "main";
    const MAX_LEN: usize = 255;

    pub fn new(name: impl Into<String>) -> Result<Self, ChangesError> {
        let name = name.into();
        if is_valid_branch_name(&name) {
            Ok(Self(name))
        } else {
            Err(ChangesError::InvalidBranchName(name))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Where to look for it, in order: the local branch, then the `origin` remote's copy (a clone
    /// that never checked `main` out still compares against it).
    pub fn candidates(&self) -> Vec<Revision> {
        let mut candidates = vec![Revision::from(self)];
        if !self.0.starts_with("origin/")
            && let Ok(remote) = Revision::new(format!("origin/{}", self.0))
        {
            candidates.push(remote);
        }
        candidates
    }
}

impl Default for BaseBranch {
    fn default() -> Self {
        Self(Self::DEFAULT.to_owned())
    }
}

impl fmt::Display for BaseBranch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "git refuses the `.lock` suffix exactly as written, not an extension"
)]
fn is_valid_branch_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= BaseBranch::MAX_LEN
        && !name.starts_with(['-', '/', '.'])
        && !name.ends_with(['/', '.'])
        && !name.ends_with(".lock")
        && !name.contains("..")
        && !name.contains("//")
        && !name.contains("@{")
        && name != "@"
        && !name
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "~^:?*[\\".contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_main() {
        assert_eq!(BaseBranch::default().as_str(), "main");
    }

    #[test]
    fn accepts_usual_branch_names() {
        for name in [
            "main",
            "develop",
            "release/1.2",
            "feature/m5-changes",
            "origin/main",
        ] {
            assert!(BaseBranch::new(name).is_ok(), "{name}");
        }
    }

    #[test]
    fn rejects_names_git_would_not_take_or_read_as_options() {
        for name in [
            "",
            "-x",
            "--output=/tmp/x",
            "a b",
            "a..b",
            "a~1",
            "a^",
            "a:b",
            "a/",
            "a.lock",
            "@",
            "a@{1}",
            "/a",
            "a//b",
            "x\n",
        ] {
            assert_eq!(
                BaseBranch::new(name),
                Err(ChangesError::InvalidBranchName(name.to_owned())),
                "{name:?}"
            );
        }
    }

    #[test]
    fn is_looked_up_locally_then_on_origin() {
        let candidates = BaseBranch::new("main").expect("valid").candidates();
        let names: Vec<_> = candidates.iter().map(Revision::as_str).collect();
        assert_eq!(names, ["main", "origin/main"]);

        let remote = BaseBranch::new("origin/dev").expect("valid").candidates();
        assert_eq!(remote.len(), 1);
    }
}
