/// How many bytes a terminal's process has printed so far (its output activity, for other
/// modules: e.g. Sessions tells a working CLI from a quiet one). It also grows while the process
/// is held back because the page has too much unread: it is printing, not quiet. Not exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountTerminalOutputQuery {
    pub terminal_id: String,
}
