use serde::Deserialize;

use crate::application::mappers::preview_navigation_view::PreviewNavigationView;

/// Take a preview to a URL (loopback only), back, forward, or reload it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct NavigatePreviewCommand {
    pub preview_id: String,
    pub navigation: PreviewNavigationView,
}
