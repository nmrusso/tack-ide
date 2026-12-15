use std::sync::Arc;

use crate::application::commands::send_review_command::SendReviewCommand;
use crate::application::mappers::review_comment_view::{ReviewCommentView, millis};
use crate::application::mappers::review_sent_view::ReviewSentView;
use crate::application::ports::review_sessions::ReviewSessions;
use crate::application::services::review_assembly::ReviewAssembly;
use crate::application::services::review_comments::ReviewComments;
use crate::application::validations::ids::{agent_id, session_id};
use crate::application::validations::worktree_path::worktree_path;
use crate::domain::types::review_error::ReviewError;

/// Sends every unsent comment of a context as one message to the session (a subagent's review
/// goes to its parent session, addressed to it), then marks them sent at the same time and
/// publishes `ReviewCommentsChanged`. A working agent's CLI queues it (`queued`); a session
/// whose CLI cannot take it refuses it and nothing is marked. So is a review that no longer reads
/// as its preview (`PreviewOutdated`): what is sent is what the user saw.
///
/// Blocking (writes to the session's terminal): `Clone` for async entry points.
#[derive(Clone)]
pub struct SendReviewHandler {
    comments: ReviewComments,
    assembly: ReviewAssembly,
    sessions: Arc<dyn ReviewSessions>,
}

impl SendReviewHandler {
    pub(crate) fn new(
        comments: ReviewComments,
        assembly: ReviewAssembly,
        sessions: Arc<dyn ReviewSessions>,
    ) -> Self {
        Self {
            comments,
            assembly,
            sessions,
        }
    }

    pub fn handle(&self, command: SendReviewCommand) -> Result<ReviewSentView, ReviewError> {
        let session_id = session_id(&command.session_id)?;
        let worktree = worktree_path(&command.worktree_path)?;
        let subagent = agent_id(command.subagent_id.as_deref())?;
        let _sending = self.comments.one_change_at_a_time();
        let mut review = self.assembly.assemble(
            session_id,
            &worktree,
            subagent.as_ref(),
            command.note.as_deref(),
        )?;
        if review.comments.is_empty() {
            return Err(ReviewError::NothingToSend);
        }
        if !review.reads_as(&command.previewed_message) {
            return Err(ReviewError::PreviewOutdated);
        }
        let delivery = self.sessions.send(session_id, &review.message)?;
        let sent_at = self.comments.now();
        for comment in &mut review.comments {
            comment.mark_sent(sent_at);
        }
        self.comments
            .repository()
            .save_all(&review.comments)
            .inspect_err(|error| {
                tracing::error!(%error, %session_id, "review sent but not marked sent");
            })?;
        if let Some(first) = review.comments.first() {
            self.comments.publish_changed(first);
        }
        tracing::info!(
            %session_id,
            comments = review.comments.len(),
            ?delivery,
            "review sent"
        );
        Ok(ReviewSentView {
            delivery: delivery.into(),
            target: (&review.target).into(),
            sent_at: millis(sent_at),
            message: review.message,
            comments: review
                .comments
                .iter()
                .map(ReviewCommentView::from)
                .collect(),
        })
    }
}
