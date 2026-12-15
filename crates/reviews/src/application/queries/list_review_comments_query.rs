use serde::Deserialize;

/// Every review comment (draft, outdated and sent) a session has on a worktree, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListReviewCommentsQuery {
    pub session_id: String,
    pub worktree_path: String,
}
