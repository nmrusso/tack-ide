use serde::Serialize;

use crate::domain::types::request_kind::RequestKind;

/// What a pending request asks: `permission` (allow / allow always / deny), `question` (answers
/// or deny), `plan` (send back with feedback from the app; approving it needs the session's
/// terminal), `openSession` (it waits in its terminal: only "open session").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum PendingRequestKindView {
    Permission,
    Question,
    Plan,
    OpenSession,
}

impl From<RequestKind> for PendingRequestKindView {
    fn from(kind: RequestKind) -> Self {
        match kind {
            RequestKind::Permission => Self::Permission,
            RequestKind::Question => Self::Question,
            RequestKind::Plan => Self::Plan,
            RequestKind::OpenSession => Self::OpenSession,
        }
    }
}
