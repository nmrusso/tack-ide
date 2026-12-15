/// Which worktree of its project's repository a folder is in (TECHNICAL.md §3.5 Session,
/// "Location"): the repository's own checkout, or one linked to it (`git worktree add`, the
/// worktrees skill's `.claude/worktrees/<name>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreeKind {
    /// The repository's own folder (git lists it first).
    Main,
    /// A worktree linked to the repository.
    Linked,
}

impl WorktreeKind {
    /// Whether it is a linked worktree, not the repository's own checkout.
    pub const fn is_linked(self) -> bool {
        matches!(self, Self::Linked)
    }
}
