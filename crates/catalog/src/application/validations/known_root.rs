use std::path::PathBuf;

use shared::RootAllowList;

use crate::application::validations::absolute_path::absolute_path;
use crate::domain::types::catalog_error::CatalogError;

/// The working tree a request is about: an absolute path the UI may ask about (an open
/// project's folder, one of its worktrees, or a live session's).
pub(crate) fn known_root(root: &str, roots: &RootAllowList) -> Result<PathBuf, CatalogError> {
    let path = absolute_path(root)?;
    if roots.allows(&path) {
        Ok(path)
    } else {
        Err(CatalogError::UnknownRoot(root.to_owned()))
    }
}
