/// Port: told what one running server sends and when its process ends (implemented by the
/// application; the launcher calls it).
pub trait LanguageServerListener: Send + Sync {
    /// One JSON-RPC message from the server's stdout, `Content-Length` framing removed. Called
    /// from a reader thread, in order.
    /// It may wait for the editor; meanwhile the server's output is not read.
    fn received(&self, message: String);

    /// The process ended (called from another thread, a `received` may be waiting): what is left
    /// of its output is little and must not wait. `exited` follows.
    fn process_ended(&self) {}

    /// The process ended (`None`: killed by a signal), after its last message. Called once.
    fn exited(&self, exit_code: Option<i32>);
}
