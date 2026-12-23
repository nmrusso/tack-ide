use std::sync::Arc;

use shared::Clock;

use crate::application::commands::follow_codex_folder_command::FollowCodexFolderCommand;
use crate::application::ports::document_sessions::DocumentSessions;
use crate::application::services::followed_folders::FollowedFolders;

/// Follows the folder of a Codex session as the session is now, and lets go of the one it left.
///
/// Blocking (starting a watch walks the folder).
#[derive(Clone)]
pub struct FollowCodexFolderHandler {
    sessions: Arc<dyn DocumentSessions>,
    followed: FollowedFolders,
    clock: Arc<dyn Clock>,
}

impl FollowCodexFolderHandler {
    pub(crate) fn new(
        sessions: Arc<dyn DocumentSessions>,
        followed: FollowedFolders,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            sessions,
            followed,
            clock,
        }
    }

    pub fn handle(&self, command: FollowCodexFolderCommand) {
        let session = self.sessions.find(command.session_id);
        self.followed
            .follow(command.session_id, session.as_ref(), self.clock.now());
    }
}
