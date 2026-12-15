use std::path::PathBuf;

use crate::domain::types::changes_error::ChangesError;

/// The folder the UI asked about, which must be absolute: a relative path would resolve against
/// the app's own working directory.
pub(crate) fn absolute_directory(directory: &str) -> Result<PathBuf, ChangesError> {
    let path = PathBuf::from(directory);
    if path.is_absolute() {
        Ok(path)
    } else {
        Err(ChangesError::RelativePath(directory.to_owned()))
    }
}
