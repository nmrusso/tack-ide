use crate::domain::model::picked_element::PickedElement;
use crate::domain::model::preview_rect::PreviewRect;

/// What the user marked in a preview's page.
#[derive(Debug, Clone, PartialEq)]
pub enum PreviewPick {
    /// An element (Element mode, a click).
    Element { element: PickedElement, url: String },
    /// A region of the page (Capture mode, a drag), in CSS pixels of its viewport.
    Region { rect: PreviewRect, url: String },
    /// Esc in the page: the picking ended without a mark.
    Cancelled,
}

impl PreviewPick {
    /// The part of the page a snapshot of the mark takes, if it marks one.
    pub fn area(&self) -> Option<PreviewRect> {
        match self {
            Self::Element { element, .. } => Some(element.rect),
            Self::Region { rect, .. } => Some(*rect),
            Self::Cancelled => None,
        }
        .filter(|rect| !rect.is_empty())
    }
}
