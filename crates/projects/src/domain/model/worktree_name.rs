use std::fmt;

use crate::domain::types::project_error::ProjectError;

/// The name of a worktree the app creates: its folder under `<root>/.claude/worktrees/` and its
/// new branch. Safe as both: 1 to 64 ASCII letters, digits, `-`, `_` or `.`, starting with a
/// letter or digit, no `..`, not ending with `.` or `.lock`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorktreeName(String);

impl WorktreeName {
    pub const MAX_LEN: usize = 64;

    #[expect(
        clippy::case_sensitive_file_extension_comparisons,
        reason = "git refuses the `.lock` suffix exactly as written, not an extension"
    )]
    /// Checks `name` against the rules above.
    ///
    /// # Errors
    ///
    /// `InvalidWorktreeName` when `name` breaks the rules above.
    pub fn new(name: impl Into<String>) -> Result<Self, ProjectError> {
        let name = name.into();
        let valid = !name.is_empty()
            && name.len() <= Self::MAX_LEN
            && name.starts_with(|c: char| c.is_ascii_alphanumeric())
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            && !name.contains("..")
            && !name.ends_with('.')
            && !name.ends_with(".lock");
        if valid {
            Ok(Self(name))
        } else {
            Err(ProjectError::InvalidWorktreeName(name))
        }
    }

    /// The `n`-th alternative when this name is taken (`name-2`, `name-3`…), shortened to fit.
    pub fn numbered(&self, n: u32) -> Self {
        let suffix = format!("-{n}");
        let keep = Self::MAX_LEN - suffix.len();
        let base: String = self.0.chars().take(keep).collect();
        let base = base.trim_end_matches(['.', '-', '_']);
        Self(format!("{base}{suffix}"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for WorktreeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_branch_and_folder_safe_names() {
        for name in ["feature-x", "m4_worktrees", "v1.2", "a", "ABC-123"] {
            assert!(WorktreeName::new(name).is_ok(), "{name}");
        }
    }

    #[test]
    fn rejects_names_unsafe_as_a_folder_or_a_branch() {
        let too_long = "a".repeat(WorktreeName::MAX_LEN + 1);
        for name in [
            "",
            "-x",
            ".hidden",
            "a/b",
            "a b",
            "a..b",
            "x.",
            "x.lock",
            "ñandú",
            "a~1",
            "a:b",
            too_long.as_str(),
        ] {
            assert_eq!(
                WorktreeName::new(name),
                Err(ProjectError::InvalidWorktreeName(name.to_owned())),
                "{name:?}"
            );
        }
    }

    #[test]
    fn numbered_alternatives_stay_valid_and_short_enough() {
        let name = WorktreeName::new("claude-1").expect("valid");
        assert_eq!(name.numbered(2).as_str(), "claude-1-2");
        let long = WorktreeName::new("a".repeat(WorktreeName::MAX_LEN)).expect("valid");
        let numbered = long.numbered(12);
        assert_eq!(numbered.as_str().len(), WorktreeName::MAX_LEN);
        assert!(WorktreeName::new(numbered.as_str()).is_ok());
    }
}
