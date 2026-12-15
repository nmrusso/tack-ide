/// Whose processes a row measures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageOwner {
    /// An open session: its CLI and everything it started.
    Session {
        session_id: String,
        name: String,
        provider: String,
        project_name: Option<String>,
    },
    /// A running terminal no session's CLI runs in: its shell and everything it started.
    /// `session_name` is its owning session's, when that session is open.
    Terminal {
        terminal_id: String,
        session_id: String,
        session_name: Option<String>,
    },
    /// The app itself (its main process, the webview's and every other process it started that
    /// belongs to no session or terminal: language servers, `gh`, the code assistant…).
    App,
}
