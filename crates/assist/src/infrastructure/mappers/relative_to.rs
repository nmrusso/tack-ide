use std::path::Path;

/// `path` shown relative to `cwd` when it is inside it.
pub(crate) fn relative_to(cwd: &Path, path: &str) -> String {
    Path::new(path)
        .strip_prefix(cwd)
        .ok()
        .and_then(|relative| relative.to_str())
        .filter(|relative| !relative.is_empty())
        .map_or_else(|| path.to_owned(), str::to_owned)
}
