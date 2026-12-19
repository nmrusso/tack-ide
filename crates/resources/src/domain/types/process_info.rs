/// One process as the system shows it at a sample (Linux: `/proc/<pid>/stat`; macOS:
/// `proc_pidinfo`; Windows: Toolhelp and the process's counters, through `sysinfo`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub parent_pid: u32,
    /// The process session it belongs to (the pid of that session's leader); Windows has none:
    /// 0 for every process there, which no process leads.
    pub session_id: u32,
    /// Its command name (`comm` on Linux: at most 15 characters; up to 31 on macOS; the
    /// executable's file name on Windows).
    pub name: String,
    /// When it started, in clock ticks since the snapshot's origin: tells a reused pid apart.
    pub start_ticks: u64,
    /// CPU time it used so far (user + system), in clock ticks.
    pub cpu_ticks: u64,
    /// Its resident set size (RSS), in bytes: shared pages count in full.
    pub resident_bytes: u64,
}
