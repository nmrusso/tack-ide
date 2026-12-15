use serde::Serialize;

use crate::domain::model::line_hunk::LineHunk;
use crate::domain::types::line_change_kind::LineChangeKind;

/// How a run of lines differs from `HEAD`; `deleted` means lines were removed after
/// `startLine` (== `endLine`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum LineChangeKindView {
    Added,
    Modified,
    Deleted,
}

/// A run of lines of the file on disk that differs from `HEAD`, 1-based and inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LineHunkView {
    pub kind: LineChangeKindView,
    pub start_line: u32,
    pub end_line: u32,
}

impl From<&LineHunk> for LineHunkView {
    fn from(hunk: &LineHunk) -> Self {
        Self {
            kind: match hunk.kind() {
                LineChangeKind::Added => LineChangeKindView::Added,
                LineChangeKind::Modified => LineChangeKindView::Modified,
                LineChangeKind::Deleted => LineChangeKindView::Deleted,
            },
            start_line: hunk.start_line(),
            end_line: hunk.end_line(),
        }
    }
}
