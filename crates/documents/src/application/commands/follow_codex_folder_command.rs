use sessions::SessionId;

/// A session started, stopped, moved or began a turn: follow the folder it works in while it is a
/// Codex one that runs, and no longer than that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FollowCodexFolderCommand {
    pub session_id: SessionId,
}
