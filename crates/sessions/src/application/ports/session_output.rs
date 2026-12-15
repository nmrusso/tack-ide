/// Port: where a session's terminal output goes (the UI's `Channel`, implemented by a gateway).
///
/// Called from the terminal's reader thread, one chunk at a time, in order.
pub trait SessionOutput: Send + Sync {
    /// Hands `chunk` on, waiting while whoever reads has too much unread (the CLI then blocks
    /// on its own writes). The first chunk never waits.
    fn send(&self, chunk: Vec<u8>);

    /// The CLI ended: a `send` that waits, and the little output that is left, go at once.
    fn process_ended(&self) {}

    /// What it sends to is gone (the UI was reloaded, another output took over): a `send` that
    /// waits returns, later chunks are dropped.
    fn release(&self) {}
}
