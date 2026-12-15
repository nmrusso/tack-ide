//! A click on a session's OS notification brings the app's window to the front and asks the
//! UI to activate that session (`focus-session`).
//!
//! Linux: the plugin reports the click (the freedesktop `default` action, as `tap`) when the
//! notification server supports actions (GNOME, KDE, dunst and most do); without it the
//! notification is only shown.

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_notification::{ActionPerformed, Notification, NotificationExt};
use tauri_specta::Event;

use crate::presentation::gateways::focus_session_event::FocusSessionEvent;
use crate::presentation::gateways::os_attention_notifier::OsAttentionNotifier;

/// Listens from now on; register before the first notification is shown (notifications
/// shown earlier report no clicks).
pub(crate) fn start<R: Runtime>(app: AppHandle<R>) {
    if app.try_state::<Notification<R>>().is_none() {
        tracing::warn!("notification clicks off: the notification plugin is not registered");
        return;
    }
    let handle = app.clone();
    let registered = app
        .notification()
        .on_action(move |performed| on_action(&handle, performed));
    if let Err(error) = registered {
        tracing::warn!(%error, "notification clicks off");
    }
}

fn on_action<R: Runtime>(app: &AppHandle<R>, performed: &ActionPerformed) {
    if performed.action_id() != "tap" {
        return;
    }
    let Some(session_id) = performed
        .notification()
        .and_then(|notification| {
            notification
                .extra()
                .get(OsAttentionNotifier::<R>::SESSION_ID)
        })
        .and_then(|id| id.as_str())
    else {
        return;
    };
    // Windows, not webview windows: one holding a run's preview has several webviews and is
    // not listed among the webview windows.
    for window in app.windows().values() {
        window.unminimize().ok();
        window.show().ok();
        window.set_focus().ok();
    }
    let event = FocusSessionEvent {
        session_id: session_id.to_owned(),
    };
    if let Err(error) = event.emit(app) {
        tracing::warn!(%error, "cannot emit FocusSessionEvent");
    }
}
