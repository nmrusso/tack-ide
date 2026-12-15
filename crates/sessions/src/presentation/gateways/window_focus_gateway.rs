//! Follows whether the app's window has the focus (`WindowEvent::Focused`), so the active
//! session is notified too while the user is in another app.

use tauri::{AppHandle, Manager, Runtime, WindowEvent};

use crate::application::commands::set_window_focus_command::SetWindowFocusCommand;
use crate::application::handlers::set_window_focus_handler::SetWindowFocusHandler;

/// Starts from the windows' current focus and follows the windows open now (the app has
/// one; windows opened later are not followed).
pub(crate) fn start<R: Runtime>(app: &AppHandle<R>, handler: SetWindowFocusHandler) {
    let windows = app.webview_windows();
    let focused = windows
        .values()
        .any(|window| window.is_focused().unwrap_or(false));
    handler.handle(SetWindowFocusCommand { focused });
    for window in windows.values() {
        let handler = handler.clone();
        window.on_window_event(move |event| {
            if let WindowEvent::Focused(focused) = event {
                handler.handle(SetWindowFocusCommand { focused: *focused });
            }
        });
    }
}
