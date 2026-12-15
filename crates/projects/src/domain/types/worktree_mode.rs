use crate::domain::types::project_error::ProjectError;

/// Whether the app creates a worktree for each new session of a project (TECHNICAL.md §3.5
/// Project): never (`Off`, the default: sessions start at the root, whatever is checked out),
/// always (`Create`), or when the user says so in the New session dialog (`Ask`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum WorktreeMode {
    #[default]
    Off,
    Create,
    Ask,
}

impl WorktreeMode {
    /// Its stored name (`off`, `create`, `ask`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Create => "create",
            Self::Ask => "ask",
        }
    }

    /// Reads a mode from its stored name.
    ///
    /// # Errors
    ///
    /// `UnknownWorktreeMode` for anything but `off`, `create` and `ask`.
    pub fn parse(name: &str) -> Result<Self, ProjectError> {
        match name {
            "off" => Ok(Self::Off),
            "create" => Ok(Self::Create),
            "ask" => Ok(Self::Ask),
            other => Err(ProjectError::UnknownWorktreeMode(other.to_owned())),
        }
    }

    /// Whether a new session gets its own worktree; `asked` is the user's answer in the New
    /// session dialog (only `Ask` reads it). `Off` never creates one.
    /// Whether sessions may get worktrees at all (`create`, `ask`): only for a git project.
    pub fn uses_worktrees(self) -> bool {
        !matches!(self, Self::Off)
    }

    pub fn creates_worktree(self, asked: bool) -> bool {
        match self {
            Self::Off => false,
            Self::Create => true,
            Self::Ask => asked,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_off_uses_no_worktrees() {
        assert!(!WorktreeMode::Off.uses_worktrees());
        assert!(WorktreeMode::Create.uses_worktrees());
        assert!(WorktreeMode::Ask.uses_worktrees());
    }

    #[test]
    fn off_never_creates_create_always_does_ask_follows_the_answer() {
        assert!(!WorktreeMode::Off.creates_worktree(true));
        assert!(WorktreeMode::Create.creates_worktree(false));
        assert!(WorktreeMode::Ask.creates_worktree(true));
        assert!(!WorktreeMode::Ask.creates_worktree(false));
        assert_eq!(WorktreeMode::default(), WorktreeMode::Off);
    }

    #[test]
    fn round_trips_its_stored_name() {
        for mode in [WorktreeMode::Off, WorktreeMode::Create, WorktreeMode::Ask] {
            assert_eq!(WorktreeMode::parse(mode.as_str()), Ok(mode));
        }
        assert_eq!(
            WorktreeMode::parse("sometimes"),
            Err(ProjectError::UnknownWorktreeMode("sometimes".to_owned()))
        );
    }
}
