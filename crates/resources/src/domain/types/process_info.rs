/// One process as the system shows it at a sample (Linux: `/proc/<pid>/stat`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub parent_pid: u32,
    /// The process session it belongs to (the pid of that session's leader).
    pub session_id: u32,
    /// Its command name (`comm`: at most 15 characters).
    pub name: String,
    /// When it started, in clock ticks since boot: tells a reused pid apart.
    pub start_ticks: u64,
    /// CPU time it used so far (user + system), in clock ticks.
    pub cpu_ticks: u64,
    /// Its resident set size (RSS), in bytes: shared pages count in full.
    pub resident_bytes: u64,
}
