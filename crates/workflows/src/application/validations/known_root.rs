use std::path::PathBuf;

use shared::RootAllowList;

use crate::application::validations::absolute_root::absolute_root;
use crate::domain::types::workflow_error::WorkflowError;

/// The working tree a request is about: an absolute path the UI may ask about (an open
/// project's folder or a live session's).
pub(crate) fn known_root(root: &str, roots: &RootAllowList) -> Result<PathBuf, WorkflowError> {
    let path = absolute_root(root)?;
    if roots.allows(&path) {
        Ok(path)
    } else {
        Err(WorkflowError::UnknownRoot(root.to_owned()))
    }
}
