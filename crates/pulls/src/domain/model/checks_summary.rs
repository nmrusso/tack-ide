use crate::domain::model::pull_request_check::PullRequestCheck;
use crate::domain::types::check_state::CheckState;
use crate::domain::types::checks_state::ChecksState;

/// The CI of a pull request at a glance: how many checks are in each state and the state of
/// the whole (one failing check fails it; otherwise one pending keeps it pending).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChecksSummary {
    pub passing: u32,
    pub failing: u32,
    pub pending: u32,
    pub skipped: u32,
}

impl ChecksSummary {
    pub fn of(checks: &[PullRequestCheck]) -> Self {
        checks.iter().fold(Self::default(), |mut summary, check| {
            match check.state {
                CheckState::Passing => summary.passing += 1,
                CheckState::Failing => summary.failing += 1,
                CheckState::Pending => summary.pending += 1,
                CheckState::Skipped => summary.skipped += 1,
            }
            summary
        })
    }

    pub fn state(&self) -> ChecksState {
        if self.failing > 0 {
            ChecksState::Failing
        } else if self.pending > 0 {
            ChecksState::Pending
        } else if self.passing > 0 {
            ChecksState::Passing
        } else {
            ChecksState::None
        }
    }

    pub fn total(&self) -> u32 {
        self.passing + self.failing + self.pending + self.skipped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(state: CheckState) -> PullRequestCheck {
        PullRequestCheck {
            name: format!("{state:?}"),
            state,
            conclusion: None,
            url: None,
            started_at: None,
            completed_at: None,
        }
    }

    fn summary(states: &[CheckState]) -> ChecksSummary {
        let checks: Vec<_> = states.iter().copied().map(check).collect();
        ChecksSummary::of(&checks)
    }

    #[test]
    fn one_failing_check_fails_the_whole() {
        let summary = summary(&[
            CheckState::Passing,
            CheckState::Pending,
            CheckState::Failing,
        ]);
        assert_eq!(summary.state(), ChecksState::Failing);
        assert_eq!(
            (summary.passing, summary.pending, summary.failing),
            (1, 1, 1)
        );
        assert_eq!(summary.total(), 3);
    }

    #[test]
    fn a_pending_check_keeps_it_pending_when_none_failed() {
        assert_eq!(
            summary(&[CheckState::Passing, CheckState::Pending]).state(),
            ChecksState::Pending
        );
    }

    #[test]
    fn passing_when_every_check_that_counts_passed() {
        assert_eq!(
            summary(&[CheckState::Passing, CheckState::Skipped]).state(),
            ChecksState::Passing
        );
    }

    #[test]
    fn none_without_checks_or_with_only_skipped_ones() {
        assert_eq!(summary(&[]).state(), ChecksState::None);
        assert_eq!(summary(&[CheckState::Skipped]).state(), ChecksState::None);
    }
}
