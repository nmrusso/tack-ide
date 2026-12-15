/// How much of one terminal's output (a session's and a run's too) may wait for the page. Past
/// it the process blocks on its own writes. Large enough that a page busy for some tens of
/// milliseconds never slows a fast build down, small enough that what is already on its way when
/// the user presses Ctrl+C is shown at once, and that dozens of terminals flooding together
/// hold a few tens of MiB.
pub const UNREAD_OUTPUT_LIMIT: usize = 512 * 1024;

/// Port: where a terminal's raw output goes (the UI's `Channel`, implemented by a gateway).
///
/// Called from the PTY's reader thread, one chunk per read (at most the host's read buffer),
/// in order.
pub trait TerminalOutput: Send + Sync {
    /// Hands `chunk` on, **waiting** while whoever reads has too much unread: meanwhile the PTY
    /// is not read, so the process blocks on its own writes (that is the backpressure). What it
    /// keeps unread is bounded. With nobody reading any more the chunk is dropped at once.
    ///
    /// Never call it holding a lock that answering, killing or replacing the output needs.
    fn send(&self, chunk: Vec<u8>);

    /// The process ended (called from another thread, a `send` may be waiting): that `send` and
    /// the little that is left in the PTY go without waiting, so the last output precedes the
    /// exit. An output that hands on to another one passes it on.
    fn process_ended(&self) {}
}
