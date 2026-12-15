use std::path::PathBuf;

/// The process that starts a provider session: run `program` with `args` and `env` in `cwd`.
///
/// `program` is the binary found on `PATH` (absolute). Arguments are separate values, never a
/// shell string. `env` holds only what the provider needs on top of the terminal's environment
/// (empty for new sessions until hooks arrive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedLaunch {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub cwd: PathBuf,
}
