use std::path::PathBuf;

use shared::Timestamp;

/// A tool call works where the last listing of the project's worktrees has none: a worktree may
/// have been created since (an agent's `git worktree add`), so the listing is asked again.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UnlistedWorktreeHint {
    /// A path inside `<folder>/.claude/worktrees/<name>`, a folder that is not a listed worktree.
    ClaudeWorktree(PathBuf),
    /// A path outside every listed worktree: git may report it as one of the repository's.
    OutsideEveryWorktree,
}

impl UnlistedWorktreeHint {
    /// How long after listing again for a hint the same hint lists again.
    pub const RELIST_AFTER_MS: i64 = 1_000;

    /// Whether the worktrees may be listed again for this hint at `now`, given when they last
    /// were for it.
    pub fn may_relist(last: Option<Timestamp>, now: Timestamp) -> bool {
        last.is_none_or(|last| now.as_millis() - last.as_millis() >= Self::RELIST_AFTER_MS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_again_at_most_once_a_second_per_hint() {
        let at = Timestamp::from_millis(10_000);
        assert!(UnlistedWorktreeHint::may_relist(None, at));
        assert!(!UnlistedWorktreeHint::may_relist(
            Some(at),
            Timestamp::from_millis(10_999)
        ));
        assert!(UnlistedWorktreeHint::may_relist(
            Some(at),
            Timestamp::from_millis(11_000)
        ));
    }
}
