use serde::{Deserialize, Serialize};

use crate::domain::model::preview_rect::PreviewRect;
use crate::domain::types::run_error::RunError;

/// A rectangle in CSS (logical) pixels (both ways): a preview slot's `getBoundingClientRect()`,
/// or a region of a page.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRectView {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl PreviewRectView {
    pub(crate) fn to_rect(self) -> Result<PreviewRect, RunError> {
        PreviewRect::new(self.x, self.y, self.width, self.height)
    }
}

impl From<PreviewRect> for PreviewRectView {
    fn from(rect: PreviewRect) -> Self {
        Self {
            x: rect.x(),
            y: rect.y(),
            width: rect.width(),
            height: rect.height(),
        }
    }
}
