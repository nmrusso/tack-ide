use serde::Deserialize;

use crate::application::mappers::preview_rect_view::PreviewRectView;

/// Open a preview at `bounds` (the pane slot's rect, logical pixels of the window) on run `runId`'s
/// URL, or on `url` (a loopback page). Its profile (cookies, storage) is `worktree`'s.
#[derive(Debug, Clone, PartialEq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OpenPreviewCommand {
    pub worktree: Option<String>,
    pub run_id: Option<String>,
    pub url: Option<String>,
    pub bounds: PreviewRectView,
    pub visible: bool,
}
