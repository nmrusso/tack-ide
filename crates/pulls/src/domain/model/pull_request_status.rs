use crate::domain::model::checks_summary::ChecksSummary;
use crate::domain::model::pull_request_check::PullRequestCheck;
use crate::domain::types::mergeable::Mergeable;
use crate::domain::types::pull_request_state::PullRequestState;
use crate::domain::types::review_decision::ReviewDecision;

/// The pull request of a branch as the host last described it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestStatus {
    pub number: u32,
    pub title: String,
    pub url: String,
    pub state: PullRequestState,
    pub is_draft: bool,
    pub head_branch: String,
    pub base_branch: String,
    /// The last commit pushed to it, when the host said.
    pub head_commit: Option<String>,
    pub checks: Vec<PullRequestCheck>,
    /// `None` when the repository asks for no review.
    pub review_decision: Option<ReviewDecision>,
    /// Review threads nobody resolved; `None` when unknown (not asked for a closed pull request,
    /// or the host did not say).
    pub unresolved_threads: Option<u32>,
    pub mergeable: Mergeable,
    /// RFC 3339, as the host gave it.
    pub updated_at: Option<String>,
}

impl PullRequestStatus {
    pub fn is_open(&self) -> bool {
        self.state == PullRequestState::Open
    }

    pub fn checks_summary(&self) -> ChecksSummary {
        ChecksSummary::of(&self.checks)
    }

    /// Its checks failing first, then pending, passing and skipped; by name within each.
    pub fn checks_by_state(&self) -> Vec<&PullRequestCheck> {
        let mut checks: Vec<&PullRequestCheck> = self.checks.iter().collect();
        checks.sort_by(|a, b| a.state.cmp(&b.state).then_with(|| a.name.cmp(&b.name)));
        checks
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::types::check_state::CheckState;

    fn check(name: &str, state: CheckState) -> PullRequestCheck {
        PullRequestCheck {
            name: name.to_owned(),
            state,
            conclusion: None,
            url: None,
            started_at: None,
            completed_at: None,
        }
    }

    fn status(checks: Vec<PullRequestCheck>) -> PullRequestStatus {
        PullRequestStatus {
            number: 7,
            title: "Add login".to_owned(),
            url: "https://github.com/acme/app/pull/7".to_owned(),
            state: PullRequestState::Open,
            is_draft: false,
            head_branch: "login".to_owned(),
            base_branch: "main".to_owned(),
            head_commit: None,
            checks,
            review_decision: None,
            unresolved_threads: None,
            mergeable: Mergeable::Unknown,
            updated_at: None,
        }
    }

    #[test]
    fn checks_come_failing_first_then_pending_passing_and_skipped_by_name() {
        let status = status(vec![
            check("lint", CheckState::Passing),
            check("e2e", CheckState::Skipped),
            check("test", CheckState::Failing),
            check("build", CheckState::Pending),
            check("audit", CheckState::Failing),
        ]);
        let names: Vec<&str> = status
            .checks_by_state()
            .iter()
            .map(|check| check.name.as_str())
            .collect();
        assert_eq!(names, ["audit", "test", "build", "lint", "e2e"]);
    }

    #[test]
    fn only_an_open_pull_request_is_open() {
        let mut status = status(Vec::new());
        assert!(status.is_open());
        status.state = PullRequestState::Merged;
        assert!(!status.is_open());
    }
}
