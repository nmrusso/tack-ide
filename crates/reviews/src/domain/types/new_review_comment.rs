use std::path::PathBuf;

use agents::AgentId;
use changes::RepoPath;
use projects::ProjectId;
use sessions::SessionId;

use crate::domain::model::comment_body::CommentBody;
use crate::domain::model::line_range::LineRange;
use crate::domain::types::diff_side::DiffSide;

/// What a new review comment is made of: its context (session, subagent, worktree), its anchor
/// (file, side, lines and the lines' text) and what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewReviewComment {
    pub project_id: ProjectId,
    pub session_id: SessionId,
    /// The subagent whose work it comments; `None`: the session's own.
    pub subagent_id: Option<AgentId>,
    /// The root of the worktree the diff is of.
    pub worktree: PathBuf,
    pub file: RepoPath,
    pub side: DiffSide,
    pub lines: LineRange,
    /// The commented lines as they were, joined with `\n`.
    pub snippet: String,
    pub body: CommentBody,
}
