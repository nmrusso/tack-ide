//! Ids as the UI sends them.

use projects::ProjectId;

use crate::domain::model::session_set::SessionSetId;
use crate::domain::types::session_error::SessionError;
use shared::SessionId;

pub(crate) fn session_id(raw: &str) -> Result<SessionId, SessionError> {
    SessionId::parse(raw).map_err(|_| SessionError::InvalidId(raw.to_owned()))
}

pub(crate) fn project_id(raw: &str) -> Result<ProjectId, SessionError> {
    ProjectId::parse(raw).map_err(|_| SessionError::InvalidId(raw.to_owned()))
}

pub(crate) fn session_set_id(raw: &str) -> Result<SessionSetId, SessionError> {
    SessionSetId::parse(raw).map_err(|_| SessionError::InvalidId(raw.to_owned()))
}
