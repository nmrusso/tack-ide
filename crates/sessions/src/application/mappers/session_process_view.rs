use crate::domain::model::session::Session;

/// An open session and the process its CLI runs as, for other modules. `name` is the session's
/// (its provider's for one an older app saved without a name); `project_name` is `None` when its
/// project is not known; `terminal_id` and `pid` are `None` while its CLI does not run (or the
/// terminal cannot name its process).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionProcessView {
    pub session_id: String,
    pub name: String,
    /// `claude` or `codex`.
    pub provider: String,
    pub project_id: String,
    pub project_name: Option<String>,
    pub terminal_id: Option<String>,
    pub pid: Option<u32>,
}

impl SessionProcessView {
    pub(crate) fn new(session: &Session, project_name: Option<String>, pid: Option<u32>) -> Self {
        let provider = session.provider().binary_name().to_owned();
        Self {
            session_id: session.id().to_string(),
            name: session
                .name()
                .map_or_else(|| provider.clone(), |name| name.as_str().to_owned()),
            provider,
            project_id: session.project_id().to_string(),
            project_name,
            terminal_id: session
                .live_terminal()
                .map(|terminal| terminal.as_str().to_owned()),
            pid,
        }
    }
}
