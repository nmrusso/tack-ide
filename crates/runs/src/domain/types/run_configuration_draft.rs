/// The fields of a run configuration as written (Project settings → Run), before their rules
/// are checked.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunConfigurationDraft {
    pub name: String,
    /// A shell command line (`pnpm dev --port $PORT`).
    pub command: String,
    /// Relative to the worktree (`""`: its root).
    pub cwd: String,
    pub env: Vec<(String, String)>,
    /// The port variable and its default port.
    pub port: Option<(String, u16)>,
    pub url_pattern: Option<String>,
}
