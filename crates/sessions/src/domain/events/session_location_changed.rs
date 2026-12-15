use std::path::PathBuf;

use shared::SessionId;

/// A session's CLI reported working in another folder than before (its agent entered or left a
/// worktree): `cwd` is where it works now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionLocationChanged {
    pub session_id: SessionId,
    pub cwd: PathBuf,
}
