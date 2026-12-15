use std::path::Path;

use crate::domain::model::run::{Run, RunId};
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::types::terminal_ref::TerminalRef;

/// The runs of this app's run (in memory: runs are not restored on startup).
pub trait RunRepository: Send + Sync {
    fn save(&self, run: Run);

    fn find(&self, id: RunId) -> Option<Run>;

    /// The run of configuration `key` in `worktree`, whatever its status.
    fn find_by_configuration(&self, key: &RunConfigurationKey, worktree: &Path) -> Option<Run>;

    /// The run whose current terminal is `terminal`.
    fn find_by_terminal(&self, terminal: &TerminalRef) -> Option<Run>;

    /// Every run, oldest first.
    fn list(&self) -> Vec<Run>;

    fn remove(&self, id: RunId) -> Option<Run>;
}
