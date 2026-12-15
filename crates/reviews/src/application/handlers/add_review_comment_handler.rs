use std::sync::Arc;

use crate::application::commands::add_review_comment_command::AddReviewCommentCommand;
use crate::application::mappers::review_comment_view::ReviewCommentView;
use crate::application::ports::review_sessions::ReviewSessions;
use crate::application::services::review_comments::ReviewComments;
use crate::application::validations::ids::{agent_id, session_id};
use crate::application::validations::repo_file::repo_file;
use crate::application::validations::worktree_path::worktree_path;
use crate::domain::model::comment_body::CommentBody;
use crate::domain::model::line_range::LineRange;
use crate::domain::model::review_comment::ReviewComment;
use crate::domain::types::new_review_comment::NewReviewComment;
use crate::domain::types::review_error::ReviewError;

/// Writes a draft comment on lines of a diff, in the project of its session; publishes
/// `ReviewCommentsChanged`.
#[derive(Clone)]
pub struct AddReviewCommentHandler {
    comments: ReviewComments,
    sessions: Arc<dyn ReviewSessions>,
}

impl AddReviewCommentHandler {
    pub(crate) fn new(comments: ReviewComments, sessions: Arc<dyn ReviewSessions>) -> Self {
        Self { comments, sessions }
    }

    pub fn handle(
        &self,
        command: AddReviewCommentCommand,
    ) -> Result<ReviewCommentView, ReviewError> {
        let session_id = session_id(&command.session_id)?;
        let new = NewReviewComment {
            project_id: self
                .sessions
                .project_of(session_id)
                .ok_or_else(|| ReviewError::SessionNotFound(command.session_id.clone()))?,
            session_id,
            subagent_id: agent_id(command.subagent_id.as_deref())?,
            worktree: worktree_path(&command.worktree_path)?,
            file: repo_file(&command.file)?,
            side: command.side.into(),
            lines: LineRange::new(command.start_line, command.end_line)?,
            snippet: command.snippet,
            body: CommentBody::new(&command.body)?,
        };
        let _changing = self.comments.one_change_at_a_time();
        let comment = ReviewComment::write(new, self.comments.now())?;
        self.comments
            .repository()
            .save_all(std::slice::from_ref(&comment))?;
        self.comments.publish_changed(&comment);
        tracing::info!(comment_id = %comment.id(), %session_id, "review comment added");
        Ok(ReviewCommentView::from(&comment))
    }
}
