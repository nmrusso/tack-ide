use std::path::PathBuf;

use crate::domain::types::codex_notification::CodexNotification;

/// One Codex `notify` call: what it reported plus the context every payload carries.
///
/// - `thread_id`: Codex's own session id (what `codex resume <id>` takes).
/// - `turn_id`: the turn the notification is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodexNotifyEvent {
    pub thread_id: Option<String>,
    pub turn_id: Option<String>,
    pub cwd: Option<PathBuf>,
    pub notification: CodexNotification,
}
