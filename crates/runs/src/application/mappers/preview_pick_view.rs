use serde::Serialize;

use crate::application::mappers::picked_element_view::PickedElementView;
use crate::application::mappers::preview_rect_view::PreviewRectView;
use crate::domain::model::preview_pick::PreviewPick;

/// What was marked in a preview, for the UI.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PreviewPickView {
    Element {
        element: PickedElementView,
        url: String,
    },
    Region {
        rect: PreviewRectView,
        url: String,
    },
    /// Esc in the page: the picking ended without a mark.
    Cancelled,
}

impl From<&PreviewPick> for PreviewPickView {
    fn from(pick: &PreviewPick) -> Self {
        match pick {
            PreviewPick::Element { element, url } => Self::Element {
                element: element.into(),
                url: url.clone(),
            },
            PreviewPick::Region { rect, url } => Self::Region {
                rect: (*rect).into(),
                url: url.clone(),
            },
            PreviewPick::Cancelled => Self::Cancelled,
        }
    }
}
