use std::path::PathBuf;

use agents::AgentId;
use changes::RepoPath;
use projects::ProjectId;
use sessions::SessionId;
use shared::Timestamp;

use crate::domain::model::comment_body::CommentBody;
use crate::domain::model::line_range::LineRange;
use crate::domain::model::review_comment::ReviewCommentId;
use crate::domain::types::diff_side::DiffSide;
use crate::domain::types::review_comment_state::ReviewCommentState;

/// Every field of a review comment, as it is stored and read back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewCommentSnapshot {
    pub id: ReviewCommentId,
    pub project_id: ProjectId,
    pub session_id: SessionId,
    pub subagent_id: Option<AgentId>,
    pub worktree: PathBuf,
    pub file: RepoPath,
    pub side: DiffSide,
    pub lines: LineRange,
    pub snippet: String,
    pub body: CommentBody,
    pub state: ReviewCommentState,
    pub created_at: Timestamp,
}
