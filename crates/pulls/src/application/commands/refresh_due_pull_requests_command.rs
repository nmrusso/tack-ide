/// Ask the host about every tracked branch that is due (polling, git changes, branches that
/// moved), at most `PullRequestFetcher::MAX_IN_FLIGHT` at a time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RefreshDuePullRequestsCommand {}
