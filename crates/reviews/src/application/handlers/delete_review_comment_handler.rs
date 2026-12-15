use crate::application::commands::delete_review_comment_command::DeleteReviewCommentCommand;
use crate::application::services::review_comments::ReviewComments;
use crate::application::validations::ids::comment_id;
use crate::domain::types::review_error::ReviewError;

/// Removes a comment; publishes `ReviewCommentsChanged`. `CommentNotFound` for one that is not
/// there.
#[derive(Clone)]
pub struct DeleteReviewCommentHandler {
    comments: ReviewComments,
}

impl DeleteReviewCommentHandler {
    pub(crate) fn new(comments: ReviewComments) -> Self {
        Self { comments }
    }

    pub fn handle(&self, command: DeleteReviewCommentCommand) -> Result<(), ReviewError> {
        let id = comment_id(&command.comment_id)?;
        let _changing = self.comments.one_change_at_a_time();
        let comment = self.comments.find(id)?;
        self.comments.repository().delete(id)?;
        self.comments.publish_changed(&comment);
        Ok(())
    }
}
