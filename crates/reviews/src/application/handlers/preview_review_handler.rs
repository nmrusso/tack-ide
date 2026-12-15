use crate::application::mappers::review_preview_view::ReviewPreviewView;
use crate::application::queries::preview_review_query::PreviewReviewQuery;
use crate::application::services::review_assembly::ReviewAssembly;
use crate::application::validations::ids::{agent_id, session_id};
use crate::application::validations::worktree_path::worktree_path;
use crate::domain::types::review_error::ReviewError;

/// The message `SendReview` would send now (no comments: just its header and note).
#[derive(Clone)]
pub struct PreviewReviewHandler {
    assembly: ReviewAssembly,
}

impl PreviewReviewHandler {
    pub(crate) fn new(assembly: ReviewAssembly) -> Self {
        Self { assembly }
    }

    pub fn handle(&self, query: PreviewReviewQuery) -> Result<ReviewPreviewView, ReviewError> {
        let session_id = session_id(&query.session_id)?;
        let worktree = worktree_path(&query.worktree_path)?;
        let subagent = agent_id(query.subagent_id.as_deref())?;
        let review = self.assembly.assemble(
            session_id,
            &worktree,
            subagent.as_ref(),
            query.note.as_deref(),
        )?;
        Ok(ReviewPreviewView::from(&review))
    }
}
