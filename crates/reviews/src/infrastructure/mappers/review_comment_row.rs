use std::path::PathBuf;

use agents::AgentId;
use changes::RepoPath;
use projects::ProjectId;
use sessions::SessionId;
use shared::Timestamp;
use sqlx::Row;
use sqlx::sqlite::SqliteRow;

use crate::domain::model::comment_body::CommentBody;
use crate::domain::model::line_range::LineRange;
use crate::domain::model::review_comment::{ReviewComment, ReviewCommentId};
use crate::domain::types::diff_side::DiffSide;
use crate::domain::types::review_comment_snapshot::ReviewCommentSnapshot;
use crate::domain::types::review_comment_state::ReviewCommentState;

/// A `review_comments` row: ids are text, timestamps milliseconds, `side` `old` / `new`,
/// `state` `draft` / `outdated` / `sent` (with `sent_at`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReviewCommentRow {
    pub(crate) id: String,
    pub(crate) project_id: String,
    pub(crate) session_id: String,
    pub(crate) subagent_id: Option<String>,
    pub(crate) worktree_path: String,
    pub(crate) file: String,
    pub(crate) side: String,
    pub(crate) start_line: i64,
    pub(crate) end_line: i64,
    pub(crate) snippet: String,
    pub(crate) body: String,
    pub(crate) state: String,
    pub(crate) created_at: i64,
    pub(crate) sent_at: Option<i64>,
}

impl ReviewCommentRow {
    pub(crate) fn read(row: &SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            project_id: row.try_get("project_id")?,
            session_id: row.try_get("session_id")?,
            subagent_id: row.try_get("subagent_id")?,
            worktree_path: row.try_get("worktree_path")?,
            file: row.try_get("file")?,
            side: row.try_get("side")?,
            start_line: row.try_get("start_line")?,
            end_line: row.try_get("end_line")?,
            snippet: row.try_get("snippet")?,
            body: row.try_get("body")?,
            state: row.try_get("state")?,
            created_at: row.try_get("created_at")?,
            sent_at: row.try_get("sent_at")?,
        })
    }

    /// The comment it holds; `Err` with the reason when the row cannot be one (it is skipped).
    pub(crate) fn into_comment(self) -> Result<ReviewComment, String> {
        let line = |value: i64| u32::try_from(value).map_err(|_| format!("line {value}"));
        let sent_at = self.sent_at.map(Timestamp::from_millis);
        Ok(ReviewComment::from_snapshot(ReviewCommentSnapshot {
            id: ReviewCommentId::parse(&self.id).map_err(|error| error.to_string())?,
            project_id: ProjectId::parse(&self.project_id).map_err(|error| error.to_string())?,
            session_id: SessionId::parse(&self.session_id).map_err(|error| error.to_string())?,
            subagent_id: self
                .subagent_id
                .as_deref()
                .map(AgentId::parse)
                .transpose()
                .map_err(|error| error.to_string())?,
            worktree: PathBuf::from(self.worktree_path),
            file: RepoPath::new(self.file).map_err(|error| error.to_string())?,
            side: DiffSide::parse(&self.side).ok_or_else(|| format!("side `{}`", self.side))?,
            lines: LineRange::new(line(self.start_line)?, line(self.end_line)?)
                .map_err(|error| error.to_string())?,
            snippet: self.snippet,
            body: CommentBody::new(&self.body).map_err(|error| error.to_string())?,
            state: ReviewCommentState::parse(&self.state, sent_at)
                .ok_or_else(|| format!("state `{}`", self.state))?,
            created_at: Timestamp::from_millis(self.created_at),
        }))
    }
}

impl From<&ReviewComment> for ReviewCommentRow {
    fn from(comment: &ReviewComment) -> Self {
        Self {
            id: comment.id().to_string(),
            project_id: comment.project_id().to_string(),
            session_id: comment.session_id().to_string(),
            subagent_id: comment.subagent_id().map(ToString::to_string),
            worktree_path: comment.worktree().display().to_string(),
            file: comment.file().to_string(),
            side: comment.side().as_str().to_owned(),
            start_line: i64::from(comment.lines().start()),
            end_line: i64::from(comment.lines().end()),
            snippet: comment.snippet().to_owned(),
            body: comment.body().to_string(),
            state: comment.state().as_str().to_owned(),
            created_at: comment.created_at().as_millis(),
            sent_at: comment.sent_at().map(Timestamp::as_millis),
        }
    }
}
