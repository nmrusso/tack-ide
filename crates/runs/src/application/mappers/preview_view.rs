use serde::Serialize;

use crate::application::mappers::pick_mode_view::PickModeView;
use crate::application::mappers::preview_rect_view::PreviewRectView;
use crate::domain::model::preview::Preview;

/// An open preview, for the UI.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PreviewView {
    /// What every preview command and event names it by.
    pub id: String,
    pub worktree: Option<String>,
    /// The run it shows, when it was opened for one.
    pub run_id: Option<String>,
    /// The page it was opened on (`preview-navigated` tells where it is now).
    pub url: String,
    pub bounds: PreviewRectView,
    pub visible: bool,
    pub picking: Option<PickModeView>,
    /// Whether the app can capture its page (Capture, a marked element's image): not on macOS
    /// yet, where the webview (WKWebView) is not reached from the app's safe Rust. Optional in the
    /// bindings (always sent): a fake backend that leaves it out means it can.
    #[specta(optional)]
    pub can_capture: bool,
}

impl PreviewView {
    /// `preview` for the UI; `can_capture`: whether its host takes snapshots.
    pub(crate) fn of(preview: &Preview, can_capture: bool) -> Self {
        Self {
            id: preview.id().to_string(),
            worktree: preview.worktree().map(|path| path.display().to_string()),
            run_id: preview.run_id().map(|id| id.to_string()),
            url: preview.url().to_string(),
            bounds: preview.bounds().into(),
            visible: preview.is_visible(),
            picking: preview.picking().map(Into::into),
            can_capture,
        }
    }
}
