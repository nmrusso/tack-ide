use crate::domain::model::preview_rect::PreviewRect;

/// What part of a preview a snapshot takes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SnapshotArea {
    /// What the preview shows now.
    Visible,
    /// The whole page, scrolled parts included.
    FullPage,
    /// A rectangle of the visible area, in CSS pixels of the page.
    Region(PreviewRect),
}
