use crate::domain::types::work_location::WorkLocation;

/// Port: where work happens — the folder of every open session (its active worktree, else where
/// its CLI runs) and the active worktree of every subagent still listed: an ended one's is
/// `Finished`, gone once the user clears it. Repeats allowed.
pub trait WorkLocations: Send + Sync {
    fn locations(&self) -> Vec<WorkLocation>;
}
