/// Lifecycle of a terminal's process. Branch on `Terminal`'s predicates, not on this enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalStatus {
    Running,
    /// The process ended; `code` is its exit code (1 when it was killed by a signal).
    Exited {
        code: u32,
    },
}
