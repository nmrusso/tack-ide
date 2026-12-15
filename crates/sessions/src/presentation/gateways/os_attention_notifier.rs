use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_notification::{Notification, NotificationExt};

use crate::application::ports::attention_notifier::AttentionNotifier;
use crate::domain::types::attention_notice::AttentionNotice;

/// `AttentionNotifier` as an OS notification (`tauri-plugin-notification`; on Linux the
/// freedesktop notification server over D-Bus). The session id travels in the notification's
/// `extra`, for `notification_click_gateway`.
pub(crate) struct OsAttentionNotifier<R: Runtime> {
    app: AppHandle<R>,
}

impl<R: Runtime> OsAttentionNotifier<R> {
    /// The key of the session id in a notification's `extra`.
    pub(crate) const SESSION_ID: &'static str = "sessionId";

    pub(crate) fn new(app: AppHandle<R>) -> Self {
        Self { app }
    }
}

impl<R: Runtime> AttentionNotifier for OsAttentionNotifier<R> {
    fn notify(&self, notice: AttentionNotice) {
        if self.app.try_state::<Notification<R>>().is_none() {
            tracing::warn!("no notification: the notification plugin is not registered");
            return;
        }
        let shown = self
            .app
            .notification()
            .builder()
            .title(notice.title)
            .body(notice.body)
            .extra(Self::SESSION_ID, notice.session_id)
            .show();
        if let Err(error) = shown {
            tracing::warn!(%error, "cannot show a notification");
        }
    }
}
