use crate::domain::model::preview::PreviewId;
use crate::domain::model::preview_rect::PreviewRect;
use crate::domain::types::pick_mode::PickMode;
use crate::domain::types::preview_navigation::PreviewNavigation;
use crate::domain::types::preview_spec::PreviewSpec;
use crate::domain::types::run_error::RunError;
use crate::domain::types::snapshot_area::SnapshotArea;

/// Port: the embedded browser views previews are (a child webview of the app's window,
/// implemented by the desktop app). Its page reports back as `PreviewEvent`s (navigation and
/// keys from the host; picks through `RecordPreviewPick`).
///
/// Calls block until the window took them; none may run on the UI thread.
pub trait PreviewHost: Send + Sync {
    /// Opens a view for `spec`.
    ///
    /// # Errors
    ///
    /// `Preview` when the window refuses the view.
    fn open(&self, spec: &PreviewSpec) -> Result<(), RunError>;

    /// Closes its view (nothing when it is gone already).
    ///
    /// # Errors
    ///
    /// `Preview` when the window refuses the call.
    fn close(&self, id: PreviewId) -> Result<(), RunError>;

    /// Moves it to `bounds` (logical pixels of the window).
    ///
    /// # Errors
    ///
    /// `PreviewNotFound` when the view is gone; `Preview` when the window refuses the call.
    fn set_bounds(&self, id: PreviewId, bounds: PreviewRect) -> Result<(), RunError>;

    /// Shows or hides its view (a hidden one keeps its page).
    ///
    /// # Errors
    ///
    /// `PreviewNotFound` when the view is gone; `Preview` when the window refuses the call.
    fn set_visible(&self, id: PreviewId, visible: bool) -> Result<(), RunError>;

    /// Navigates it (URL, back, forward, reload).
    ///
    /// # Errors
    ///
    /// `PreviewNotFound` when the view is gone; `Preview` when the window refuses the call.
    fn navigate(&self, id: PreviewId, navigation: &PreviewNavigation) -> Result<(), RunError>;

    /// Turns on Element or Capture mode in the page.
    ///
    /// # Errors
    ///
    /// `PreviewNotFound` when the view is gone; `Preview` when the window refuses the call.
    fn start_picking(&self, id: PreviewId, mode: PickMode) -> Result<(), RunError>;

    /// Turns Element or Capture mode off.
    ///
    /// # Errors
    ///
    /// `PreviewNotFound` when the view is gone; `Preview` when the window refuses the call.
    fn stop_picking(&self, id: PreviewId) -> Result<(), RunError>;

    /// Whether it can take snapshots (`snapshot`): WebKitGTK's own on Linux, none on macOS yet.
    fn takes_snapshots(&self) -> bool;

    /// A PNG of `area`, taken natively (device pixels; the page cannot forge it).
    ///
    /// # Errors
    ///
    /// `PreviewNotFound` when the view is gone; `Preview` when the snapshot cannot be taken.
    fn snapshot(&self, id: PreviewId, area: SnapshotArea) -> Result<Vec<u8>, RunError>;
}
