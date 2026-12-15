use shared::Timestamp;

use crate::domain::types::project_error::ProjectError;

/// Listing a project's worktrees failed (git broken, or past its timeout) at `at`. While it is
/// recent the same failure is the answer: git is not asked again on every lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeListingFailure {
    pub at: Timestamp,
    pub error: ProjectError,
}

impl WorktreeListingFailure {
    /// How long a failure stands before git is asked again.
    pub const RETRY_AFTER_MS: i64 = 5_000;

    /// The failure still stands at `now`.
    pub fn is_recent(&self, now: Timestamp) -> bool {
        now.as_millis() - self.at.as_millis() < Self::RETRY_AFTER_MS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stands_for_five_seconds() {
        let failure = WorktreeListingFailure {
            at: Timestamp::from_millis(10_000),
            error: ProjectError::Git("timed out".to_owned()),
        };
        assert!(failure.is_recent(Timestamp::from_millis(10_000)));
        assert!(failure.is_recent(Timestamp::from_millis(14_999)));
        assert!(!failure.is_recent(Timestamp::from_millis(15_000)));
    }
}
