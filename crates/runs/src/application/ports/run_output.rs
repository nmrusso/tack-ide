/// Port: where a run's raw terminal output goes (the UI's `Channel`, implemented by a gateway;
/// the module's own tap that scans it for the URL and keeps the recent output).
///
/// Called from the PTY's reader thread, one chunk at a time, in order.
pub trait RunOutput: Send + Sync {
    /// Hands `chunk` on, waiting while whoever reads has too much unread (the run's process then
    /// blocks on its own writes). The first chunk never waits.
    fn send(&self, chunk: Vec<u8>);

    /// The process ended: a `send` that waits, and the little output that is left, go at once.
    fn process_ended(&self) {}

    /// Another view took over, or the run is forgotten: a `send` that waits returns, later
    /// chunks are dropped.
    fn release(&self) {}
}
