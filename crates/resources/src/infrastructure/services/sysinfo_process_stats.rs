use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::domain::model::process_snapshot::ProcessSnapshot;
use crate::domain::services::process_stats::ProcessStats;
use crate::domain::types::process_info::ProcessInfo;
use crate::domain::types::resource_error::ResourceError;

/// Start and CPU times are counted in milliseconds.
const TICKS_PER_SECOND: u64 = 1_000;

/// Windows has no process sessions: every process is in this one, which no process leads.
const NO_SESSION: u32 = 0;

/// `ProcessStats` on Windows's process table, through `sysinfo` (a safe API over Toolhelp's
/// snapshot and each process's own counters):
///
/// - every running process (an exited one is not listed, even while a handle keeps its pid), each
///   with its parent, executable name, start time (whole seconds), CPU time (user + kernel,
///   `GetProcessTimes`, in milliseconds) and working set (`GetProcessMemoryInfo`);
/// - its parent only while that one started before it: a parent that ended leaves its pid to
///   whatever reuses it, which is no parent;
/// - no process sessions: the trees by parent pid are the whole grouping (a process whose parent
///   ended belongs to nobody's tree, as on Linux a daemon outside any session would);
/// - a process the user may not open (another user's, a protected one) keeps its place in the
///   tree with no CPU or memory;
/// - memory is its private bytes (`PrivateUsage`, Task Manager's "Commit size"), read with the
///   snapshot: no shared page, so a tree adds up as PSS does on Linux. Task Manager's "Memory"
///   column is the private *working set*, which no safe API reads; private bytes also count the
///   private pages that are paged out, so they read at or above it.
///
/// Times are milliseconds since 1970 (start times are wall-clock times), so the snapshot's
/// "uptime" is the time since 1970 too: only differences between two snapshots matter.
pub(crate) struct SysinfoProcessStats {
    own_pid: u32,
    /// The CPUs the app may use (its affinity; Windows has no cgroup quota).
    cpu_count: u32,
    /// Each process's private bytes, as the last snapshot read them.
    private_bytes: Mutex<HashMap<u32, u64>>,
}

impl SysinfoProcessStats {
    /// This process and the CPUs it may use (read once).
    pub(crate) fn system() -> Self {
        let cpu_count = std::thread::available_parallelism()
            .ok()
            .map_or(1, |count| u32::try_from(count.get()).unwrap_or(u32::MAX));
        Self {
            own_pid: std::process::id(),
            cpu_count,
            private_bytes: Mutex::new(HashMap::new()),
        }
    }
}

impl ProcessStats for SysinfoProcessStats {
    fn snapshot(&self) -> Result<ProcessSnapshot, ResourceError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| ResourceError::Unavailable("the clock is before 1970".to_owned()))?;
        let mut system = System::new().map_err(|error| {
            ResourceError::Unavailable(format!("the process table cannot be read: {error}"))
        })?;
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );
        let table = system.processes();
        // Pid 0 is the idle process, which is no process of anyone's.
        let processes: Vec<ProcessInfo> = table
            .iter()
            .filter(|(pid, _)| pid.as_u32() != 0)
            .map(|(pid, process)| info(*pid, process, table))
            .collect();
        let private_bytes = table
            .iter()
            .map(|(pid, process)| (pid.as_u32(), process.virtual_memory()))
            .filter(|(_, bytes)| *bytes > 0)
            .collect();
        *self
            .private_bytes
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = private_bytes;
        Ok(ProcessSnapshot::new(
            Duration::from_millis(u64::try_from(now.as_millis()).unwrap_or(u64::MAX)),
            TICKS_PER_SECOND,
            self.cpu_count,
            processes,
        ))
    }

    fn proportional_memory(&self, pid: u32) -> Option<u64> {
        self.private_bytes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&pid)
            .copied()
    }

    fn own_pid(&self) -> u32 {
        self.own_pid
    }
}

/// `process` (`pid`) as the domain sees it, its parent checked against `table`.
fn info(pid: Pid, process: &Process, table: &HashMap<Pid, Process>) -> ProcessInfo {
    let parent_pid = process
        .parent()
        .filter(|parent| *parent != pid)
        .filter(|parent| {
            // A start time it may not read is 0: the parent is then taken as it is.
            table.get(parent).is_some_and(|parent| {
                process.start_time() == 0 || parent.start_time() <= process.start_time()
            })
        })
        .map_or(0, Pid::as_u32);
    ProcessInfo {
        pid: pid.as_u32(),
        parent_pid,
        session_id: NO_SESSION,
        name: process.name().to_string_lossy().into_owned(),
        start_ticks: process.start_time().saturating_mul(TICKS_PER_SECOND),
        cpu_ticks: process.accumulated_cpu_time(),
        resident_bytes: process.memory(),
    }
}
