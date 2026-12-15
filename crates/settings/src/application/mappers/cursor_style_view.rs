use serde::{Deserialize, Serialize};

use crate::domain::types::cursor_style::CursorStyle;

/// The terminal cursor for the UI: `"block"`, `"bar"` or `"underline"` (xterm's `cursorStyle`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum CursorStyleView {
    Block,
    Bar,
    Underline,
}

impl From<CursorStyle> for CursorStyleView {
    fn from(style: CursorStyle) -> Self {
        match style {
            CursorStyle::Block => Self::Block,
            CursorStyle::Bar => Self::Bar,
            CursorStyle::Underline => Self::Underline,
        }
    }
}

impl From<CursorStyleView> for CursorStyle {
    fn from(style: CursorStyleView) -> Self {
        match style {
            CursorStyleView::Block => Self::Block,
            CursorStyleView::Bar => Self::Bar,
            CursorStyleView::Underline => Self::Underline,
        }
    }
}
