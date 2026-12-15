use std::path::Path;
use std::sync::Arc;

use agents::AgentId;
use sessions::SessionId;

use crate::application::ports::subagent_directory::SubagentDirectory;
use crate::application::services::review_comments::ReviewComments;
use crate::domain::model::review_comment::ReviewComment;
use crate::domain::services::review_composer;
use crate::domain::types::composed_review::ComposedReview;
use crate::domain::types::review_error::ReviewError;
use crate::domain::types::review_target::ReviewTarget;

/// Puts a review together (preview and send): the unsent comments of its context, who it is
/// about (a subagent named through the Agents module) and its message.
#[derive(Clone)]
pub(crate) struct ReviewAssembly {
    comments: ReviewComments,
    subagents: Arc<dyn SubagentDirectory>,
}

impl ReviewAssembly {
    pub(crate) fn new(comments: ReviewComments, subagents: Arc<dyn SubagentDirectory>) -> Self {
        Self {
            comments,
            subagents,
        }
    }

    pub(crate) fn assemble(
        &self,
        session_id: SessionId,
        worktree: &Path,
        subagent: Option<&AgentId>,
        note: Option<&str>,
    ) -> Result<ComposedReview, ReviewError> {
        let comments: Vec<_> = self
            .comments
            .repository()
            .of_context(session_id, worktree)?
            .into_iter()
            .filter(ReviewComment::is_unsent)
            .collect();
        let target = match subagent {
            Some(agent_id) => self.subagents.target(session_id, agent_id),
            None => ReviewTarget::Session,
        };
        Ok(review_composer::compose(target, worktree, comments, note))
    }
}
