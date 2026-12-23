//! The previews' host (`runs::PreviewHost`): every preview is a child webview of the app's
//! window (`main`), labelled `preview-<id>`, laid over the DOM rect the UI reports.
//!
//! - Isolation: its own profile folder (cookies, storage, cache) per worktree; the picker script
//!   (`preview_picker.js`) injected before the page's scripts; the page may call nothing but
//!   `plugin:preview|pick` (`capabilities/preview.json`).
//! - Navigation stays on loopback (the guard, never the app's own origin): any other is blocked,
//!   before it is requested and again before its page is shown (`navigation_guards`); a new
//!   window the page opens goes to the system browser (http/https), or into the preview when it
//!   is a loopback page.
//! - A preview is made empty and navigates once its guards are on it: no page runs before them.
//! - On Linux (WebKitGTK): URL, title and back/forward state follow WebKit's signals (they fire
//!   for `pushState` too) → `PreviewNavigated`; app shortcuts pressed in a preview are taken from
//!   the native key events (the page cannot synthesize them) → `PreviewKeyPressed`; snapshots
//!   are WebKit's own, in device pixels.
//! - On macOS (WKWebView) and Windows (WebView2): the URL of each finished load, no snapshots
//!   (`takes_snapshots`), no native keys; their webviews' own APIs need `unsafe`.
//!
//! Every call blocks until the window took it; none runs on the UI thread (the commands run
//! their handlers off it).

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use runs::wiring::preview_label;
use runs::{
    NavigationGuard, PickMode, PreviewEvent, PreviewHost, PreviewId, PreviewNavigation,
    PreviewRect, PreviewSpec, RunError, SnapshotArea,
};
use shared::{EventBus, FailureCause};
use storage::{app_data_dir_in, create_own_private_dir};
use tauri::webview::{NewWindowResponse, WebviewBuilder};
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, Rect, Runtime, Url, Webview, WebviewUrl, Wry,
};
#[cfg(not(target_os = "linux"))]
use tauri_plugin_opener::OpenerExt;

/// The label of the app's own window and webview.
pub const MAIN: &str = "main";

/// Injected into every preview before its page's scripts.
const PICKER: &str = include_str!("preview_picker.js");

/// Where the previews keep their profiles and snapshots: `<data_dir>/tack-ide/preview`.
///
/// # Errors
///
/// There is no data dir, and no private folder can be made in the temp folder either.
pub fn preview_files_dir() -> io::Result<PathBuf> {
    preview_files_dir_in(dirs::data_dir().as_deref(), &std::env::temp_dir())
}

/// `preview_files_dir` for a given data dir; without one, a new private folder in `temp`, for this
/// run only (the profiles hold the pages' logins: never a folder others could have made).
///
/// # Errors
///
/// There is no data dir, and no private folder can be made in `temp`.
pub fn preview_files_dir_in(data_dir: Option<&Path>, temp: &Path) -> io::Result<PathBuf> {
    match data_dir {
        Some(data_dir) => Ok(app_data_dir_in(data_dir).join("preview")),
        None => create_own_private_dir(temp, "tack-ide-preview"),
    }
}

/// The previews of the app's window. Concrete over `Wry`: snapshots and the native hooks reach
/// WebKit through `with_webview`.
pub struct ChildWebviewPreviewHost {
    app: AppHandle<Wry>,
    events: Arc<dyn EventBus<PreviewEvent>>,
}

impl ChildWebviewPreviewHost {
    /// Previews in `app`'s main window; what they report goes to `events`.
    pub fn new(app: AppHandle<Wry>, events: Arc<dyn EventBus<PreviewEvent>>) -> Self {
        Self { app, events }
    }

    fn webview(&self, id: PreviewId) -> Result<Webview<Wry>, RunError> {
        self.app
            .get_webview(&preview_label(id))
            .ok_or_else(|| RunError::PreviewNotFound(id))
    }
}

/// A webview failure, keeping the webview's error (or the reason) as the cause.
fn failed(cause: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> RunError {
    RunError::Preview(FailureCause::boxed(cause.into()))
}

fn rect_of(bounds: PreviewRect) -> Rect {
    Rect {
        position: LogicalPosition::new(bounds.x(), bounds.y()).into(),
        size: LogicalSize::new(bounds.width(), bounds.height()).into(),
    }
}

/// The picker's mode name (`__tackPicker.start(<mode>)`).
fn picker_mode(mode: PickMode) -> &'static str {
    match mode {
        PickMode::Element => "element",
        PickMode::Region => "region",
    }
}

/// Whether a preview may show `url`: a page its guard allows, and one the URL parser of the
/// webview's library reads too (it would not ask the guard about another).
pub fn may_show(guard: &NavigationGuard, url: &str) -> bool {
    url.parse::<Url>().is_ok() && guard.allows_text(url)
}

/// Whether `url` is a web page on another computer (what the system browser is for).
fn is_page_elsewhere(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && !matches!(
            url.host_str(),
            Some("localhost" | "127.0.0.1" | "[::1]" | "0.0.0.0" | "[::]") | None
        )
}

impl PreviewHost for ChildWebviewPreviewHost {
    fn open(&self, spec: &PreviewSpec) -> Result<(), RunError> {
        let window = self
            .app
            .get_window(MAIN)
            .ok_or_else(|| failed("the app's window is gone"))?;
        let label = preview_label(spec.id);
        let url: Url = spec.url.as_str().parse().map_err(failed)?;
        let blank: Url = "about:blank".parse().map_err(failed)?;
        let navigation_guard = spec.guard.clone();
        let new_window_guard = spec.guard.clone();
        let app = self.app.clone();
        let own_label = label.clone();
        let builder = WebviewBuilder::new(&label, WebviewUrl::External(blank))
            .initialization_script(PICKER)
            .data_directory(spec.profile_dir.clone())
            // Loopback only, never the app's own origin; everything else stays put.
            .on_navigation(move |url| may_show(&navigation_guard, url.as_str()))
            .on_new_window(move |url, _features| {
                open_elsewhere(&app, &own_label, &new_window_guard, url);
                NewWindowResponse::Deny
            });
        // Without WebKitGTK's signals: the URL of every finished load.
        #[cfg(not(target_os = "linux"))]
        let builder = {
            let (id, events) = (spec.id, self.events.clone());
            builder.on_page_load(move |_, payload| {
                if payload.event() == tauri::webview::PageLoadEvent::Finished {
                    events.publish(PreviewEvent::Navigated(runs::PreviewNavigated {
                        preview_id: id,
                        url: payload.url().to_string(),
                        title: None,
                        can_go_back: true,
                        can_go_forward: true,
                    }));
                }
            })
        };
        let webview = window
            .add_child(
                builder,
                LogicalPosition::new(spec.bounds.x(), spec.bounds.y()),
                LogicalSize::new(spec.bounds.width(), spec.bounds.height()),
            )
            .map_err(failed)?;
        if !spec.visible {
            webview.hide().map_err(failed)?;
        }
        #[cfg(target_os = "linux")]
        native::follow(&webview, spec.id, spec.guard.clone(), self.events.clone())?;
        webview.navigate(url).map_err(failed)
    }

    fn close(&self, id: PreviewId) -> Result<(), RunError> {
        match self.app.get_webview(&preview_label(id)) {
            Some(webview) => webview.close().map_err(failed),
            None => Ok(()),
        }
    }

    fn set_bounds(&self, id: PreviewId, bounds: PreviewRect) -> Result<(), RunError> {
        self.webview(id)?
            .set_bounds(rect_of(bounds))
            .map_err(failed)
    }

    fn set_visible(&self, id: PreviewId, visible: bool) -> Result<(), RunError> {
        let webview = self.webview(id)?;
        if visible {
            webview.show().map_err(failed)
        } else {
            webview.hide().map_err(failed)
        }
    }

    fn navigate(&self, id: PreviewId, navigation: &PreviewNavigation) -> Result<(), RunError> {
        let webview = self.webview(id)?;
        match navigation {
            PreviewNavigation::To(url) => webview
                .navigate(url.as_str().parse().map_err(failed)?)
                .map_err(failed),
            PreviewNavigation::Back => webview.eval("history.back()").map_err(failed),
            PreviewNavigation::Forward => webview.eval("history.forward()").map_err(failed),
            PreviewNavigation::Reload => webview.reload().map_err(failed),
        }
    }

    fn start_picking(&self, id: PreviewId, mode: PickMode) -> Result<(), RunError> {
        self.webview(id)?
            .eval(format!(
                "window.__tackPicker && window.__tackPicker.start({:?})",
                picker_mode(mode)
            ))
            .map_err(failed)
    }

    fn stop_picking(&self, id: PreviewId) -> Result<(), RunError> {
        self.webview(id)?
            .eval("window.__tackPicker && window.__tackPicker.stop()")
            .map_err(failed)
    }

    /// WebKitGTK's own snapshots (Linux). WKWebView's (`takeSnapshot`) and WebView2's
    /// (`CapturePreview`) are not reached from the app's safe Rust: macOS and Windows take none
    /// yet, and the UI turns Capture off there.
    fn takes_snapshots(&self) -> bool {
        cfg!(target_os = "linux")
    }

    fn snapshot(&self, id: PreviewId, area: SnapshotArea) -> Result<Vec<u8>, RunError> {
        let webview = self.webview(id)?;
        #[cfg(target_os = "linux")]
        {
            let scale = webview.window().scale_factor().map_err(failed)?;
            native::snapshot(&webview, area, scale)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (webview, area);
            Err(failed(
                "this system's webview takes no snapshots of previews",
            ))
        }
    }
}

/// A new window the page asked for: a loopback page opens in the preview itself, a page on
/// another computer in the system browser; nothing else.
fn open_elsewhere(app: &AppHandle<Wry>, label: &str, guard: &NavigationGuard, url: Url) {
    if guard.allows_text(url.as_str()) {
        let app = app.clone();
        let label = label.to_owned();
        // Off the UI thread: the callback runs on it.
        std::thread::spawn(move || {
            if let Some(webview) = app.get_webview(&label)
                && let Err(error) = webview.navigate(url)
            {
                tracing::warn!(%error, "a preview's new window could not open in it");
            }
        });
    } else if is_page_elsewhere(&url) {
        open_in_browser(app, &url);
    }
}

/// Opens a web page (`http` or `https`, nothing else) in the system's browser; `false` when it
/// could not be asked to. On Linux not through the opener plugin, which starts the browser with
/// the app's own environment: the AppImage's libraries, in an AppImage.
pub fn open_in_browser<R: Runtime>(app: &AppHandle<R>, url: &Url) -> bool {
    if !matches!(url.scheme(), "http" | "https") {
        tracing::warn!(scheme = url.scheme(), "not a web page: not opened");
        return false;
    }
    #[cfg(target_os = "linux")]
    let opened = {
        let _ = app;
        process::open_with_desktop(url.as_str())
    };
    #[cfg(not(target_os = "linux"))]
    let opened = app.opener().open_url(url.as_str(), None::<&str>);
    opened
        .inspect_err(|error| tracing::warn!(%error, "a link could not open in the browser"))
        .is_ok()
}

/// A key as `KeyboardEvent.key` names it, from GDK's keyval name and its character.
pub fn key_name(gdk_name: &str, character: Option<char>) -> String {
    if let Some(character) = character.filter(|c| !c.is_control() && !c.is_whitespace()) {
        return character.to_string();
    }
    match gdk_name {
        "Tab" | "ISO_Left_Tab" => "Tab",
        "Return" | "KP_Enter" => "Enter",
        "BackSpace" => "Backspace",
        "space" => " ",
        "Left" => "ArrowLeft",
        "Right" => "ArrowRight",
        "Up" => "ArrowUp",
        "Down" => "ArrowDown",
        "Page_Up" => "PageUp",
        "Page_Down" => "PageDown",
        other => other,
    }
    .to_owned()
}

#[cfg(target_os = "linux")]
mod native {
    use std::cell::Cell;
    use std::sync::Arc;
    use std::sync::mpsc;
    use std::time::Duration;

    use gtk::glib::Propagation;
    use gtk::prelude::WidgetExt;
    use runs::{
        NavigationGuard, PreviewEvent, PreviewId, PreviewKey, PreviewKeyPressed, PreviewNavigated,
        RunError, SnapshotArea,
    };
    use shared::EventBus;
    use tauri::{Webview, Wry};
    use webkit2gtk::{LoadEvent, SnapshotOptions, SnapshotRegion, WebView, WebViewExt};

    use super::{failed, key_name, may_show};
    use crate::navigation_guards::native::{mute_ipc_elsewhere, refuse_responses};

    /// How long a snapshot may take before it is given up.
    const SNAPSHOT_TIMEOUT: Duration = Duration::from_secs(10);

    /// Guards the preview (responses, IPC), then reports its navigation (every URI change,
    /// `pushState` included; titles; loads) and the app shortcuts pressed in it.
    pub(super) fn follow(
        webview: &Webview<Wry>,
        id: PreviewId,
        guard: NavigationGuard,
        events: Arc<dyn EventBus<PreviewEvent>>,
    ) -> Result<(), RunError> {
        webview
            .with_webview(move |platform| {
                let view = platform.inner();
                let shown = guard.clone();
                refuse_responses(&view, move |url| may_show(&shown, url));
                let heard = guard.clone();
                mute_ipc_elsewhere(&view, move |url| may_show(&heard, url));
                let report = {
                    let events = events.clone();
                    move |view: &WebView| {
                        let Some(url) = view.uri().map(|uri| uri.to_string()) else {
                            return;
                        };
                        // `notify::uri` briefly shows a URL navigation then blocks.
                        if !may_show(&guard, &url) {
                            return;
                        }
                        events.publish(PreviewEvent::Navigated(PreviewNavigated {
                            preview_id: id,
                            url,
                            title: view
                                .title()
                                .map(|title| title.to_string())
                                .filter(|title| !title.is_empty()),
                            can_go_back: view.can_go_back(),
                            can_go_forward: view.can_go_forward(),
                        }));
                    }
                };
                let on_uri = report.clone();
                view.connect_uri_notify(move |view| on_uri(view));
                let on_title = report.clone();
                view.connect_title_notify(move |view| on_title(view));
                view.connect_load_changed(move |view, event| {
                    if event == LoadEvent::Finished {
                        report(view);
                    }
                });
                // The handler fires twice per press: once is enough.
                let last_press = Cell::new(None::<u32>);
                view.connect_key_press_event(move |_, key| {
                    if last_press.replace(Some(key.time())) == Some(key.time()) {
                        return Propagation::Proceed;
                    }
                    let state = key.state();
                    let keyval = key.keyval();
                    let pressed = PreviewKey {
                        key: key_name(
                            keyval.name().as_deref().unwrap_or_default(),
                            keyval.to_unicode(),
                        ),
                        ctrl: state.contains(gdk::ModifierType::CONTROL_MASK),
                        shift: state.contains(gdk::ModifierType::SHIFT_MASK),
                        alt: state.contains(gdk::ModifierType::MOD1_MASK),
                        meta: state.intersects(
                            gdk::ModifierType::META_MASK | gdk::ModifierType::SUPER_MASK,
                        ),
                    };
                    if !pressed.is_app_shortcut() {
                        return Propagation::Proceed;
                    }
                    events.publish(PreviewEvent::KeyPressed(PreviewKeyPressed {
                        preview_id: id,
                        key: pressed,
                    }));
                    Propagation::Stop
                });
            })
            .map_err(failed)
    }

    /// A PNG of `area` from WebKit itself (device pixels: a region is scaled by `scale`). Waits
    /// for it off the UI thread.
    pub(super) fn snapshot(
        webview: &Webview<Wry>,
        area: SnapshotArea,
        scale: f64,
    ) -> Result<Vec<u8>, RunError> {
        let (region, crop) = match area {
            SnapshotArea::Visible => (SnapshotRegion::Visible, None),
            SnapshotArea::FullPage => (SnapshotRegion::FullDocument, None),
            SnapshotArea::Region(rect) => (SnapshotRegion::Visible, Some(rect.to_device(scale))),
        };
        let (sender, receiver) = mpsc::channel();
        webview
            .with_webview(move |platform| {
                platform.inner().snapshot(
                    region,
                    SnapshotOptions::NONE,
                    None::<&webkit2gtk::gio::Cancellable>,
                    move |result| {
                        let png = result
                            .map_err(|error| error.to_string())
                            .and_then(|surface| encode(surface, crop));
                        let _ = sender.send(png);
                    },
                );
            })
            .map_err(failed)?;
        receiver
            .recv_timeout(SNAPSHOT_TIMEOUT)
            .map_err(|_| failed("the preview did not answer the snapshot"))?
            .map_err(failed)
    }

    fn encode(
        surface: cairo::Surface,
        crop: Option<(i32, i32, i32, i32)>,
    ) -> Result<Vec<u8>, String> {
        let image = cairo::ImageSurface::try_from(surface)
            .map_err(|_| "the snapshot is not an image".to_owned())?;
        let (x, y, width, height) = crop.unwrap_or_else(|| (0, 0, image.width(), image.height()));
        let (x, y) = (x.min(image.width()), y.min(image.height()));
        let (width, height) = (width.min(image.width() - x), height.min(image.height() - y));
        if width <= 0 || height <= 0 {
            return Err("the area is outside the preview".to_owned());
        }
        let pixbuf = gdk::pixbuf_get_from_surface(&image, x, y, width, height)
            .ok_or_else(|| "the snapshot could not be read".to_owned())?;
        pixbuf
            .save_to_bufferv("png", &[])
            .map_err(|error| error.to_string())
    }
}
