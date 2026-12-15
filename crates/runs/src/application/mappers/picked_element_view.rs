use serde::Serialize;

use crate::application::mappers::preview_rect_view::PreviewRectView;
use crate::domain::model::picked_element::PickedElement;

/// An element marked in a preview, as its page described it.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PickedElementView {
    pub selector: String,
    pub tag: String,
    pub element_id: Option<String>,
    pub classes: Vec<String>,
    /// In CSS pixels of the page's viewport.
    pub rect: PreviewRectView,
    /// Rounded CSS pixels.
    pub width: u32,
    pub height: u32,
    /// The start of its text.
    pub text: String,
    /// Its source location, when the page's framework tells (dev builds).
    pub source: Option<String>,
}

impl From<&PickedElement> for PickedElementView {
    fn from(element: &PickedElement) -> Self {
        let (width, height) = element.size();
        Self {
            selector: element.selector.clone(),
            tag: element.tag.clone(),
            element_id: element.element_id.clone(),
            classes: element.classes.clone(),
            rect: element.rect.into(),
            width,
            height,
            text: element.text.clone(),
            source: element.source.clone(),
        }
    }
}
