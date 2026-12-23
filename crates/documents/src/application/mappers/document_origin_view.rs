use serde::Serialize;

use crate::domain::types::document_origin::DocumentOrigin;

/// Why a session has a document: its agent (or a subagent) `"written"` it, an answer `"named"`
/// it, or it was `"printed"` in the terminal and the user clicked it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum DocumentOriginView {
    Written,
    Named,
    Printed,
}

impl From<DocumentOrigin> for DocumentOriginView {
    fn from(origin: DocumentOrigin) -> Self {
        match origin {
            DocumentOrigin::Written => Self::Written,
            DocumentOrigin::Named => Self::Named,
            DocumentOrigin::Printed => Self::Printed,
        }
    }
}
