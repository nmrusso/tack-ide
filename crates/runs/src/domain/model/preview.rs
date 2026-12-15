use std::path::{Path, PathBuf};

use shared::Id;

use crate::domain::model::preview_rect::PreviewRect;
use crate::domain::model::preview_url::PreviewUrl;
use crate::domain::model::run::RunId;
use crate::domain::types::pick_mode::PickMode;

pub type PreviewId = Id<Preview>;

/// An embedded browser showing a run's page (or any loopback URL) at a place of the window.
/// It shows while it is visible and previews are not suspended (an overlay of the app is open:
/// the native view would be drawn over it).
#[derive(Debug, Clone, PartialEq)]
pub struct Preview {
    id: PreviewId,
    worktree: Option<PathBuf>,
    run_id: Option<RunId>,
    url: PreviewUrl,
    bounds: PreviewRect,
    visible: bool,
    picking: Option<PickMode>,
}

impl Preview {
    pub fn opened(
        id: PreviewId,
        worktree: Option<PathBuf>,
        run_id: Option<RunId>,
        url: PreviewUrl,
        bounds: PreviewRect,
        visible: bool,
    ) -> Self {
        Self {
            id,
            worktree,
            run_id,
            url,
            bounds,
            visible,
            picking: None,
        }
    }

    pub fn move_to(&mut self, bounds: PreviewRect) {
        self.bounds = bounds;
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    /// Whether its view is on screen: visible, and previews are not suspended.
    pub fn shows(&self, suspended: bool) -> bool {
        self.visible && !suspended
    }

    /// The page it shows now.
    pub fn navigated(&mut self, url: PreviewUrl) {
        self.url = url;
    }

    pub fn start_picking(&mut self, mode: PickMode) {
        self.picking = Some(mode);
    }

    /// A pick (or a cancel) ends the picking.
    pub fn stop_picking(&mut self) {
        self.picking = None;
    }

    pub fn is_picking(&self) -> bool {
        self.picking.is_some()
    }

    /// Whether it shows run `run_id`.
    pub fn shows_run(&self, run_id: RunId) -> bool {
        self.run_id == Some(run_id)
    }

    pub fn id(&self) -> PreviewId {
        self.id
    }

    pub fn worktree(&self) -> Option<&Path> {
        self.worktree.as_deref()
    }

    pub fn run_id(&self) -> Option<RunId> {
        self.run_id
    }

    pub fn url(&self) -> &PreviewUrl {
        &self.url
    }

    pub fn bounds(&self) -> PreviewRect {
        self.bounds
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn picking(&self) -> Option<PickMode> {
        self.picking
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::navigation_guard::NavigationGuard;

    fn preview(run: Option<RunId>) -> Preview {
        Preview::opened(
            PreviewId::new(),
            Some(PathBuf::from("/work/app")),
            run,
            PreviewUrl::parse("http://localhost:5173/", &NavigationGuard::default()).unwrap(),
            PreviewRect::new(0.0, 0.0, 100.0, 100.0).unwrap(),
            true,
        )
    }

    #[test]
    fn it_shows_while_visible_and_not_suspended() {
        let mut preview = preview(None);
        assert!(preview.shows(false));
        assert!(!preview.shows(true));
        preview.set_visible(false);
        assert!(!preview.shows(false));
    }

    #[test]
    fn it_knows_the_run_it_shows() {
        let run = RunId::new();
        assert!(preview(Some(run)).shows_run(run));
        assert!(!preview(None).shows_run(run));
    }

    #[test]
    fn picking_starts_and_stops() {
        let mut preview = preview(None);
        preview.start_picking(PickMode::Region);
        assert_eq!(preview.picking(), Some(PickMode::Region));
        preview.stop_picking();
        assert!(!preview.is_picking());
    }
}
