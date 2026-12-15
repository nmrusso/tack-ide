/// Where a pull request is in its life (a draft is an open one marked `is_draft`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PullRequestState {
    Open,
    Closed,
    Merged,
}
