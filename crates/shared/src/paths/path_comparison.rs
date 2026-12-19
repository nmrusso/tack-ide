//! How two paths compare as the system compares the files they name: component by component
//! (so `/` and `\` separate alike on Windows), regardless of case on Windows, whose file systems
//! ignore it (`C:\Work\App` is `c:\work\app`), exactly elsewhere. Nothing is read from the
//! filesystem: a link is not followed (canonicalize first when that matters).

use std::ffi::OsStr;
use std::path::{Component, Path};

/// Whether `a` and `b` name the same file.
pub fn is_same_path(a: &Path, b: &Path) -> bool {
    let mut left = a.components();
    let mut right = b.components();
    loop {
        match (left.next(), right.next()) {
            (None, None) => return true,
            (Some(x), Some(y)) if same_component(x, y) => {}
            _ => return false,
        }
    }
}

/// Whether `path` is `folder` or under it (`/work/app-old` is not under `/work/app`).
pub fn is_within(path: &Path, folder: &Path) -> bool {
    let mut inner = path.components();
    for outer in folder.components() {
        match inner.next() {
            Some(component) if same_component(component, outer) => {}
            _ => return false,
        }
    }
    true
}

fn same_component(a: Component<'_>, b: Component<'_>) -> bool {
    if cfg!(windows) {
        same_text_in_any_case(a.as_os_str(), b.as_os_str())
    } else {
        a == b
    }
}

/// Unicode case folding where both are text (Windows folds more than ASCII), ASCII otherwise.
fn same_text_in_any_case(a: &OsStr, b: &OsStr) -> bool {
    match (a.to_str(), b.to_str()) {
        (Some(a), Some(b)) => a == b || a.to_lowercase() == b.to_lowercase(),
        _ => a.eq_ignore_ascii_case(b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_itself_and_within_itself() {
        let path = Path::new("/work/app");
        assert!(is_same_path(path, path));
        assert!(is_within(path, path));
    }

    #[test]
    fn a_sibling_with_a_common_prefix_is_not_within() {
        assert!(!is_within(
            Path::new("/work/app-old"),
            Path::new("/work/app")
        ));
        assert!(is_within(
            Path::new("/work/app/src"),
            Path::new("/work/app")
        ));
        assert!(!is_within(Path::new("/work"), Path::new("/work/app")));
        assert!(!is_same_path(
            Path::new("/work/app/src"),
            Path::new("/work/app")
        ));
    }

    #[test]
    fn the_case_matters_only_off_windows() {
        let (lower, upper) = (Path::new("/work/app/émile"), Path::new("/Work/APP/ÉMILE"));
        assert_eq!(is_same_path(lower, upper), cfg!(windows));
        assert_eq!(is_within(&lower.join("x"), upper), cfg!(windows));
    }

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "Windows only: drive letters and `\\` separators"
    )]
    fn on_windows_drives_and_separators_compare_as_windows_does() {
        assert!(is_same_path(
            Path::new(r"c:\work\app"),
            Path::new("C:/Work/App/")
        ));
        assert!(is_within(
            Path::new("C:/work/app/src/main.rs"),
            Path::new(r"c:\WORK\app")
        ));
        assert!(!is_same_path(Path::new(r"C:\work"), Path::new(r"D:\work")));
    }
}
