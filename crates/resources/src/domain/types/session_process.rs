/// An open session as Resources measures it: who it is and the pid its CLI runs as (`None` while
/// it does not run).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionProcess {
    pub session_id: String,
    pub name: String,
    /// `claude` or `codex`.
    pub provider: String,
    pub project_name: Option<String>,
    pub pid: Option<u32>,
}
