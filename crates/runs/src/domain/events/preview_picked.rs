use std::path::PathBuf;

use crate::domain::model::preview::PreviewId;
use crate::domain::model::preview_pick::PreviewPick;

/// Something was marked in a preview (or the picking was cancelled); `snapshot` is the PNG the
/// app saved of the mark, when it could take one.
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewPicked {
    pub preview_id: PreviewId,
    pub pick: PreviewPick,
    pub snapshot: Option<PathBuf>,
}
