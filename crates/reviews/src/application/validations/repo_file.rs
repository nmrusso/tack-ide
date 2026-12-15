use changes::RepoPath;

use crate::domain::types::review_error::ReviewError;

/// A file path relative to its worktree root, as the change lists give it.
pub(crate) fn repo_file(raw: &str) -> Result<RepoPath, ReviewError> {
    RepoPath::new(raw).map_err(|error| ReviewError::InvalidPath {
        path: raw.to_owned(),
        reason: error.to_string(),
    })
}
