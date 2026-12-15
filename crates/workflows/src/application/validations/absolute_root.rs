use std::path::PathBuf;

use crate::domain::types::workflow_error::WorkflowError;

/// The working tree a request is about: an absolute path.
pub(crate) fn absolute_root(root: &str) -> Result<PathBuf, WorkflowError> {
    let path = PathBuf::from(root);
    if path.is_absolute() {
        Ok(path)
    } else {
        Err(WorkflowError::InvalidInput(format!(
            "the root must be an absolute path, got `{root}`"
        )))
    }
}
