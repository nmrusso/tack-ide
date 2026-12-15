use crate::domain::model::session_name::SessionName;
use shared::SessionId;

/// A session got a new name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRenamed {
    pub session_id: SessionId,
    pub name: SessionName,
}
