use std::path::PathBuf;

use shared::{AbsolutePath, PathError};

use crate::domain::types::catalog_error::CatalogError;

/// A path the request names: absolute, without `..` or control characters, normalized by the
/// kernel's `AbsolutePath` (one spelling per worktree or file).
pub(crate) fn absolute_path(path: &str) -> Result<PathBuf, CatalogError> {
    AbsolutePath::parse(path)
        .map(AbsolutePath::into_path_buf)
        .map_err(|error| {
            let rule = match error {
                PathError::ControlCharacter => "must not contain control characters",
                PathError::ParentDir => "must not contain `..`",
                PathError::NotAbsolute | PathError::NotRelative => "must be absolute",
            };
            CatalogError::InvalidInput(format!("the path {rule}, got `{path}`"))
        })
}
