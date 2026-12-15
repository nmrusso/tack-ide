/// Port: the editor's end of a server connection (the UI's `Channel`, implemented by a
/// gateway). Messages come in order.
pub trait LanguageClient: Send + Sync {
    /// One JSON-RPC message from the server (body only, as received), from the server's reader
    /// thread: **waits** while the editor has too much unread, so the server blocks on its own
    /// output. The first message never waits.
    fn message(&self, message: String);

    /// A JSON-RPC message the bridge answers itself, on the thread of the editor's own request:
    /// never waits.
    fn reply(&self, message: String);

    /// The server is being stopped or its process ended: a `message` that waits, and the few
    /// that are left, go at once.
    fn server_ending(&self) {}

    /// The server's process ended (`None`: killed by a signal). Never waits. Nothing follows.
    fn exited(&self, exit_code: Option<i32>);

    /// Another client took over: a `message` that waits returns, later ones are dropped.
    fn release(&self) {}
}
