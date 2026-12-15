use serde::Serialize;

use crate::application::mappers::session_set_entry_error_view::SessionSetEntryErrorView;

/// What restoring one entry of a set gave, and what the UI does next with it:
/// - `{ result: "resume", layoutSlot, sessionId, cwd, cwdMissing }`: a new session awaiting its
///   launch; `restoreSession` resumes its conversation (if its CLI then fails — the
///   conversation is gone — `restartSession` starts it fresh, with a notice).
/// - `{ result: "fresh", layoutSlot, sessionId, cwd, cwdMissing }`: a new session with no
///   conversation to resume (a Codex session whose id was never found); `restartSession` starts
///   it, with a notice.
/// - `{ result: "failed", layoutSlot, error, message }`: no session (it could not be saved).
///
/// `cwd` is where it comes back; `cwdMissing`: its folder (a worktree) is gone, so it comes back
/// at the project's root — say so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(
    tag = "result",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SessionSetEntryRestoreView {
    Resume {
        layout_slot: String,
        session_id: String,
        cwd: String,
        cwd_missing: bool,
    },
    Fresh {
        layout_slot: String,
        session_id: String,
        cwd: String,
        cwd_missing: bool,
    },
    Failed {
        layout_slot: String,
        error: SessionSetEntryErrorView,
        message: String,
    },
}

impl SessionSetEntryRestoreView {
    /// The key the set's layout names this entry's pane by.
    pub fn layout_slot(&self) -> &str {
        match self {
            Self::Resume { layout_slot, .. }
            | Self::Fresh { layout_slot, .. }
            | Self::Failed { layout_slot, .. } => layout_slot,
        }
    }
}
