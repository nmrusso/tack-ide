use std::path::PathBuf;

use crate::domain::model::navigation_guard::NavigationGuard;
use crate::domain::model::preview::PreviewId;
use crate::domain::model::preview_rect::PreviewRect;
use crate::domain::model::preview_url::PreviewUrl;

/// What a preview's webview is opened with.
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewSpec {
    pub id: PreviewId,
    pub url: PreviewUrl,
    /// Where the page's cookies, storage and cache live: one folder per worktree, so two
    /// worktrees on two ports do not share logins (cookies are not port-scoped).
    pub profile_dir: PathBuf,
    /// Where it sits in the window, in logical pixels.
    pub bounds: PreviewRect,
    pub visible: bool,
    /// What the page may navigate to by itself.
    pub guard: NavigationGuard,
}
