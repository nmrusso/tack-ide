/// The folder a terminal's process works in now (it may have `cd`'d since it started), for
/// other modules: e.g. Sessions follows a Codex session into a worktree. Not exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindTerminalDirectoryQuery {
    pub terminal_id: String,
}
