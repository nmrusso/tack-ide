/// What the bridge does with a message the editor sends to its server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientMessageRoute {
    /// Pass it to the server unchanged.
    Forward,
    /// Do not pass it: answer the editor with this message instead (a repeated `initialize`).
    Reply(String),
    /// Do not pass it and do not answer (the `initialized` that follows a replayed `initialize`).
    Drop,
}
