//! Ids as the UI sends them.

use sessions::SessionId;

use crate::domain::types::document_error::DocumentError;

pub(crate) fn session_id(raw: &str) -> Result<SessionId, DocumentError> {
    SessionId::parse(raw).map_err(|_| DocumentError::InvalidId(raw.to_owned()))
}
