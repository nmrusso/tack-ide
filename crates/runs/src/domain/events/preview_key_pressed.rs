use crate::domain::model::preview::PreviewId;
use crate::domain::types::preview_key::PreviewKey;

/// An app shortcut was pressed while a preview had the keyboard (the page never sees it as the
/// app's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewKeyPressed {
    pub preview_id: PreviewId,
    pub key: PreviewKey,
}
