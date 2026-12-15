use std::path::PathBuf;

use shared::RootAllowList;

use crate::domain::types::pulls_error::PullsError;

/// The folder a request is about: absolute (a relative one would resolve against the app's own
/// working directory), and one the UI may ask about (an open project's folder or a live
/// session's, or inside one).
pub(crate) fn known_folder(folder: &str, roots: &RootAllowList) -> Result<PathBuf, PullsError> {
    let path = PathBuf::from(folder);
    if !path.is_absolute() {
        return Err(PullsError::RelativePath(folder.to_owned()));
    }
    if roots.allows(&path) {
        Ok(path)
    } else {
        Err(PullsError::UnknownRoot(folder.to_owned()))
    }
}
