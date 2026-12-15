use crate::domain::types::check_state::CheckState;

/// One CI check of a pull request (a check run or a commit status).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestCheck {
    pub name: String,
    pub state: CheckState,
    /// What the host said, lowercase (`success`, `timed_out`, `in_progress`…); `None` when it
    /// said nothing.
    pub conclusion: Option<String>,
    /// Where its details are.
    pub url: Option<String>,
    /// RFC 3339, as the host gave it.
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
}
