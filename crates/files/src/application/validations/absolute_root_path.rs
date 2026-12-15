use std::path::PathBuf;

use crate::domain::types::files_error::FilesError;

/// The root the UI sent, which must be absolute: a relative one would resolve against the app's
/// own working directory, which means nothing to the user.
pub(crate) fn absolute_root_path(root: &str) -> Result<PathBuf, FilesError> {
    let path = PathBuf::from(root);
    if path.is_absolute() {
        Ok(path)
    } else {
        Err(FilesError::RelativeRoot(root.to_owned()))
    }
}
