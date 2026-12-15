use std::path::PathBuf;

use sessions::SessionId;

/// What a run's terminal starts: `program` with `args` in `cwd`, with `env` on top of the
/// user's environment, owned by `session_id`, at `cols`×`rows`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunLaunch {
    pub session_id: SessionId,
    pub cwd: PathBuf,
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub cols: u16,
    pub rows: u16,
}
