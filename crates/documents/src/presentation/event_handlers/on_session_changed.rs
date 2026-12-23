//! `SessionEvent` (the Session module) → `FollowCodexFolder`, for the changes that decide whether
//! a session's folder is followed and which: its status, where it works, its close.

use sessions::SessionEvent;
use shared::{EventSubscription, SharedError};

use crate::application::commands::follow_codex_folder_command::FollowCodexFolderCommand;
use crate::application::handlers::follow_codex_folder_handler::FollowCodexFolderHandler;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    sessions: EventSubscription<SessionEvent>,
    follow: FollowCodexFolderHandler,
) -> Result<(), SharedError> {
    sessions.spawn_subscriber("documents.on_session_changed", move |event| {
        let session_id = match event {
            SessionEvent::StatusChanged(changed) => changed.session_id,
            SessionEvent::WorkContextChanged(changed) => changed.session_id,
            SessionEvent::Closed(closed) => closed.session_id,
            _ => return,
        };
        follow.handle(FollowCodexFolderCommand { session_id });
    })?;
    Ok(())
}
