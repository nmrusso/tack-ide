use std::path::PathBuf;

/// An absolute path of this system from its Unix spelling, for tests that name folders which need
/// not exist (`/work/app`): the same text on Unix, on drive `C:` with `\` separators on Windows
/// (`C:\work\app`), where a path without a drive is not absolute. What the app builds under it
/// (`root.join(..)`, a `RelativePath` resolved) is spelled alike, so expected paths are written
/// with this too. A relative text is returned as it is.
pub fn abs(unix: &str) -> String {
    if cfg!(windows) && unix.starts_with('/') {
        format!("C:{}", unix.replace('/', "\\"))
    } else {
        unix.to_owned()
    }
}

/// [`abs`] as a path.
pub fn abs_path(unix: &str) -> PathBuf {
    PathBuf::from(abs(unix))
}
