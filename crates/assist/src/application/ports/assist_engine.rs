use std::sync::Arc;

use crate::domain::types::assist_error::AssistError;
use crate::domain::types::engine_event::EngineEvent;
use crate::domain::types::engine_run::EngineRun;

/// Where an engine reports a run's events (called from the engine's own thread).
pub type EngineReport = Arc<dyn Fn(EngineEvent) + Send + Sync>;

/// Port: an agent CLI that answers a prompt read-only (it may read and search the project, never
/// write), streaming what it does. Implementations: `ClaudeHeadless` (`claude -p`) and
/// `CodexExec` (`codex exec`).
pub trait AssistEngine: Send + Sync {
    /// Starts `run` in the background and returns once the CLI started — or could not
    /// (`NotStarted`: `CliMissing`, or `Failed` with the spawn error as its cause), and then
    /// nothing is reported. Once started, `report` receives
    /// the run's events in order, ending with exactly one `Finished` or `Failed`: `Timeout`
    /// past the run's timeout, `Cancelled` once its cancellation is cancelled (the CLI's whole
    /// process group is killed in both cases).
    ///
    /// # Errors
    ///
    /// An `AssistError` when the run cannot start (the CLI is missing or cannot be spawned);
    /// nothing is reported then.
    fn start(&self, run: EngineRun, report: EngineReport) -> Result<(), AssistError>;
}
