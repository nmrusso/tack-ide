use std::path::PathBuf;

use shared::RootAllowList;

use crate::application::validations::absolute_directory::absolute_directory;
use crate::domain::types::changes_error::ChangesError;

/// The folder a request is about: absolute, and one the UI may ask about (an open project's
/// folder or a live session's, or inside one).
pub(crate) fn known_directory(
    directory: &str,
    roots: &RootAllowList,
) -> Result<PathBuf, ChangesError> {
    let path = absolute_directory(directory)?;
    if roots.allows(&path) {
        Ok(path)
    } else {
        Err(ChangesError::UnknownRoot(directory.to_owned()))
    }
}
