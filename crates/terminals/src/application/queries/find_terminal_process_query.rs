/// The pid of the process a terminal started (the leader of its process session: the shell or
/// the CLI it runs), for other modules: e.g. Resources measures its process tree. Not exposed to
/// the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindTerminalProcessQuery {
    pub terminal_id: String,
}
