//! Ids as the UI sends them.

use agents::AgentId;
use sessions::SessionId;

use crate::domain::model::review_comment::ReviewCommentId;
use crate::domain::types::review_error::ReviewError;

pub(crate) fn session_id(raw: &str) -> Result<SessionId, ReviewError> {
    SessionId::parse(raw).map_err(|_| ReviewError::InvalidId(raw.to_owned()))
}

pub(crate) fn comment_id(raw: &str) -> Result<ReviewCommentId, ReviewError> {
    ReviewCommentId::parse(raw).map_err(|_| ReviewError::InvalidId(raw.to_owned()))
}

pub(crate) fn agent_id(raw: Option<&str>) -> Result<Option<AgentId>, ReviewError> {
    raw.map(|raw| AgentId::parse(raw).map_err(|_| ReviewError::InvalidId(raw.to_owned())))
        .transpose()
}
