use crate::domain::model::process_snapshot::ProcessSnapshot;
use crate::domain::types::resource_error::ResourceError;

/// Port: what the system says about its processes (Linux: `/proc`; macOS: `libproc`; Windows:
/// `sysinfo`).
pub trait ProcessStats: Send + Sync {
    /// Every process now: parent, process session, name, start time, CPU time and RSS, with the
    /// time now (since boot on Linux, since 1970 on macOS and Windows: start times are counted from the
    /// same moment), the clock tick rate and the CPU count (online CPUs, no more than the app's
    /// CPU affinity and cgroup quota allow). Processes that end while it reads are left out.
    ///
    /// # Errors
    ///
    /// Only when the process table cannot be read at all.
    fn snapshot(&self) -> Result<ProcessSnapshot, ResourceError>;

    /// `pid`'s memory in bytes, when it can be read (`None`: it ended, it is not readable, or the
    /// kernel does not say): its proportional set size (PSS) on Linux, its physical footprint
    /// (Activity Monitor's Memory) on macOS, its private bytes (Task Manager's Commit size) on
    /// Windows.
    fn proportional_memory(&self, pid: u32) -> Option<u64>;

    /// The app's own pid (the root of its process tree).
    fn own_pid(&self) -> u32;
}
