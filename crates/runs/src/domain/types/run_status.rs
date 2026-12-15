/// Lifecycle of a run. Branch on `Run`'s predicates, not on this enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunStatus {
    /// Its process runs.
    Running,
    /// Asked to stop: its process group got the hang-up, the exit has not arrived yet.
    Stopping,
    /// Being restarted: its old process was told to end, its new one is not spawned yet (it
    /// may be waiting for its port). It keeps its port; nothing else changes it meanwhile.
    Restarting,
    /// Its process ended by itself with `code` (1 when a signal killed it).
    Exited { code: u32 },
    /// Its process ended because the user stopped it.
    Stopped,
    /// Its process could not be started.
    Failed { message: String },
}
