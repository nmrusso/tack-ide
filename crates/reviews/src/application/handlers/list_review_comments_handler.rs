use crate::application::mappers::review_comment_view::ReviewCommentView;
use crate::application::queries::list_review_comments_query::ListReviewCommentsQuery;
use crate::application::services::review_comments::ReviewComments;
use crate::application::validations::ids::session_id;
use crate::application::validations::worktree_path::worktree_path;
use crate::domain::types::review_error::ReviewError;

/// Every comment a session has on a worktree (draft, outdated and sent), oldest first.
#[derive(Clone)]
pub struct ListReviewCommentsHandler {
    comments: ReviewComments,
}

impl ListReviewCommentsHandler {
    pub(crate) fn new(comments: ReviewComments) -> Self {
        Self { comments }
    }

    pub fn handle(
        &self,
        query: ListReviewCommentsQuery,
    ) -> Result<Vec<ReviewCommentView>, ReviewError> {
        let session_id = session_id(&query.session_id)?;
        let worktree = worktree_path(&query.worktree_path)?;
        Ok(self
            .comments
            .repository()
            .of_context(session_id, &worktree)?
            .iter()
            .map(ReviewCommentView::from)
            .collect())
    }
}
