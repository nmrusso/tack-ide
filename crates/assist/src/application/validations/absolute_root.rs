use std::path::PathBuf;

use crate::domain::types::assist_error::AssistError;

/// The root the UI sent, as an absolute path.
pub(crate) fn absolute_root(root: &str) -> Result<PathBuf, AssistError> {
    let path = PathBuf::from(root.trim());
    if path.is_absolute() {
        Ok(path)
    } else {
        Err(AssistError::invalid_input(
            "root",
            format!("must be an absolute path, got `{root}`"),
        ))
    }
}
