use crate::domain::events::preview_key_pressed::PreviewKeyPressed;
use crate::domain::events::preview_navigated::PreviewNavigated;
use crate::domain::events::preview_picked::PreviewPicked;

/// Everything previews report, on one bus (so subscribers see them in order).
#[derive(Debug, Clone, PartialEq)]
pub enum PreviewEvent {
    Navigated(PreviewNavigated),
    Picked(PreviewPicked),
    KeyPressed(PreviewKeyPressed),
}
