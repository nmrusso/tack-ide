use crate::application::commands::update_review_comment_command::UpdateReviewCommentCommand;
use crate::application::mappers::review_comment_view::ReviewCommentView;
use crate::application::services::review_comments::ReviewComments;
use crate::application::validations::ids::comment_id;
use crate::domain::model::comment_body::CommentBody;
use crate::domain::types::review_error::ReviewError;

/// Changes what an unsent comment says; publishes `ReviewCommentsChanged` when it changed.
#[derive(Clone)]
pub struct UpdateReviewCommentHandler {
    comments: ReviewComments,
}

impl UpdateReviewCommentHandler {
    pub(crate) fn new(comments: ReviewComments) -> Self {
        Self { comments }
    }

    pub fn handle(
        &self,
        command: UpdateReviewCommentCommand,
    ) -> Result<ReviewCommentView, ReviewError> {
        let id = comment_id(&command.comment_id)?;
        let body = CommentBody::new(&command.body)?;
        let _changing = self.comments.one_change_at_a_time();
        let mut comment = self.comments.find(id)?;
        if comment.edit(body)? {
            self.comments
                .repository()
                .save_all(std::slice::from_ref(&comment))?;
            self.comments.publish_changed(&comment);
        }
        Ok(ReviewCommentView::from(&comment))
    }
}
