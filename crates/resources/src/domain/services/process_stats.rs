use crate::domain::model::process_snapshot::ProcessSnapshot;
use crate::domain::types::resource_error::ResourceError;

/// Port: what the system says about its processes (Linux: `/proc`).
pub trait ProcessStats: Send + Sync {
    /// Every process now: parent, process session, name, start time, CPU time and RSS, with the
    /// time since boot, the clock tick rate and the CPU count (online CPUs, no more than the app's
    /// CPU affinity and cgroup quota allow). Processes that end while it reads are left out.
    ///
    /// # Errors
    ///
    /// Only when the process table cannot be read at all.
    fn snapshot(&self) -> Result<ProcessSnapshot, ResourceError>;

    /// `pid`'s proportional set size (PSS) in bytes, when it can be read (`None`: it ended, it
    /// is not readable, or the kernel does not say).
    fn proportional_memory(&self, pid: u32) -> Option<u64>;

    /// The app's own pid (the root of its process tree).
    fn own_pid(&self) -> u32;
}
