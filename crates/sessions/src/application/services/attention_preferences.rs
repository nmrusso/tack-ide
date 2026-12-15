use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use shared::MutexExt;

use crate::domain::types::notification_texts::NotificationTexts;
use shared::{SessionId, Timestamp};

/// What deciding on an OS notification needs from the UI: the session the user is looking at
/// (it gets none while the app's window has the focus) and the notification texts in the
/// user's language; and when a subagent's request was last notified, to not say it twice.
pub(crate) struct AttentionPreferences {
    active: Mutex<Option<SessionId>>,
    window_focused: AtomicBool,
    texts: Mutex<Option<NotificationTexts>>,
    /// When a subagent's request was last notified, by session.
    subagent_notified: Mutex<HashMap<SessionId, Timestamp>>,
}

impl Default for AttentionPreferences {
    /// The window starts focused (the user just opened the app) until told otherwise.
    fn default() -> Self {
        Self {
            active: Mutex::new(None),
            window_focused: AtomicBool::new(true),
            texts: Mutex::new(None),
            subagent_notified: Mutex::new(HashMap::new()),
        }
    }
}

impl AttentionPreferences {
    /// How long after a subagent's request was notified the CLI's own word about a prompt of that
    /// session is about the same request (Claude's comes 6 s after the prompt shows).
    const SAME_PROMPT: Duration = Duration::from_secs(30);

    pub(crate) fn subagent_notified(&self, session: SessionId, at: Timestamp) {
        self.subagent_notified.lock_unpoisoned().insert(session, at);
    }

    /// A prompt `session` is said to show at `at` is the request of a subagent already notified.
    pub(crate) fn is_notified_prompt(&self, session: SessionId, at: Timestamp) -> bool {
        self.subagent_notified
            .lock_unpoisoned()
            .get(&session)
            .is_some_and(|notified| at.saturating_duration_since(*notified) <= Self::SAME_PROMPT)
    }

    pub(crate) fn set_active(&self, session: Option<SessionId>) {
        *self.active.lock_unpoisoned() = session;
    }

    pub(crate) fn is_active(&self, session: SessionId) -> bool {
        *self.active.lock_unpoisoned() == Some(session)
    }

    pub(crate) fn set_window_focused(&self, focused: bool) {
        self.window_focused.store(focused, Ordering::Relaxed);
    }

    /// The user is looking at `session`: it is the active one and the window has the focus.
    pub(crate) fn is_looked_at(&self, session: SessionId) -> bool {
        self.window_focused.load(Ordering::Relaxed) && self.is_active(session)
    }

    pub(crate) fn set_texts(&self, texts: NotificationTexts) {
        *self.texts.lock_unpoisoned() = Some(texts);
    }

    pub(crate) fn texts(&self) -> Option<NotificationTexts> {
        self.texts.lock_unpoisoned().clone()
    }
}
