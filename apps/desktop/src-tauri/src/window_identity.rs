//! The id the desktop knows the app's windows by: how a dock finds their icon and name.
//!
//! On Wayland a dock matches the window's app id to a desktop entry, by its `StartupWMClass` and
//! then its file name. GTK 3 sends the program name (`g_get_prgname`) as the app id, which it
//! takes from `argv[0]` unless it is set before; so it is set here, and does not depend on how the
//! app was launched. On X11 it is the window's `WM_CLASS`.
//!
//! It is the name of the installed executable, which is what Tauri's bundler writes as
//! `StartupWMClass` in the `.deb`'s and the AppImage's entry. It is not the bundle identifier, which
//! names the webview's data folders and the single-instance service. `app.enableGTKAppId` stays off:
//! in GTK 3 it does not change the app id.

/// The app id of the app's windows, and `StartupWMClass` of its desktop entries.
pub const APP_ID: &str = "tack-ide";

/// Names this process's windows [`APP_ID`]. Call it before GTK starts: GTK keeps a name already
/// set.
pub fn set_app_id() {
    #[cfg(target_os = "linux")]
    gtk::glib::set_prgname(Some(APP_ID));
}
