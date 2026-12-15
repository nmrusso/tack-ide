//! Ids as the UI sends them.

use shared::SessionId;

use crate::domain::types::inbox_error::InboxError;

pub(crate) fn session_id(raw: &str) -> Result<SessionId, InboxError> {
    SessionId::parse(raw).map_err(|_| InboxError::InvalidSessionId(raw.to_owned()))
}
