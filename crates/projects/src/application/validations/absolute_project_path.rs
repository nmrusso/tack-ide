use std::path::PathBuf;

use crate::domain::types::project_error::ProjectError;

/// The folder the user asked for, which must be absolute: a relative path would resolve against
/// the app's own working directory, which means nothing to the user.
pub(crate) fn absolute_project_path(path: &str) -> Result<PathBuf, ProjectError> {
    let requested = PathBuf::from(path);
    if requested.is_absolute() {
        Ok(requested)
    } else {
        Err(ProjectError::RelativePath(path.to_owned()))
    }
}
