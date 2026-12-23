//! Where a path written by an agent or printed in a terminal may be: `~` is the user's folder, a
//! relative one is in the folders its agent works in. Nothing is asked of the disk here.

use std::path::{Path, PathBuf};

/// The longest path looked at, in bytes.
pub(crate) const MAX_LENGTH: usize = 4096;

/// `text` names another machine (`//host/share`, `\\host\share`) or a device namespace
/// (`\\?\`, `\\.\`), whatever the system: even asking whether it exists reaches it.
pub(crate) fn is_network(text: &str) -> bool {
    let mut characters = text.chars();
    let is_separator = |character: Option<char>| matches!(character, Some('/' | '\\'));
    is_separator(characters.next()) && is_separator(characters.next())
}

/// A file the kernel makes up (a process' memory, its environment), not one of the user's.
pub(crate) fn is_of_the_kernel(path: &Path) -> bool {
    ["/proc", "/sys"].iter().any(|root| path.starts_with(root))
}

/// Every place `text` may be, in the order to look: itself when absolute, under `home` for `~/`,
/// else in each of `folders`. None for what is no path or a network one, nor in a folder on
/// another machine.
pub(crate) fn places(text: &str, home: Option<&Path>, folders: &[PathBuf]) -> Vec<PathBuf> {
    if !is_path(text) || is_network(text) {
        return Vec::new();
    }
    if let Some(rest) = text.strip_prefix("~/").or_else(|| text.strip_prefix("~\\")) {
        return home
            .map(|home| home.join(rest))
            .into_iter()
            .filter(|path| is_local(path))
            .collect();
    }
    let path = Path::new(text);
    if path.is_absolute() {
        return vec![path.to_path_buf()];
    }
    folders
        .iter()
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(path))
        .filter(|path| is_local(path))
        .collect()
}

/// `text` could be a path: not empty, not too long, no control character.
pub(crate) fn is_path(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_LENGTH && !text.chars().any(char::is_control)
}

/// Absolute and not on another machine (what a joined path became).
fn is_local(path: &Path) -> bool {
    path.is_absolute() && path.to_str().is_some_and(|text| !is_network(text))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<String> {
        places(
            text,
            Some(Path::new("/home/ana")),
            &["/work/tree".into(), "/work/app".into()],
        )
        .iter()
        .map(|path| path.display().to_string())
        .collect()
    }

    #[test]
    fn absolute_home_and_relative_paths_have_their_places() {
        assert_eq!(found("/tmp/a.png"), ["/tmp/a.png"]);
        assert_eq!(found("~/shots/a.png"), ["/home/ana/shots/a.png"]);
        assert_eq!(
            found("docs/a.md"),
            ["/work/tree/docs/a.md", "/work/app/docs/a.md"]
        );
        assert_eq!(found("./a.md")[0], "/work/tree/./a.md");
    }

    #[test]
    fn a_network_path_has_no_place() {
        for text in [
            "//host/share/a.png",
            "\\\\host\\share\\a.png",
            "/\\host/a.png",
            "\\/host/a.png",
            "\\\\?\\C:\\a.png",
        ] {
            assert!(is_network(text), "{text}");
            assert!(found(text).is_empty(), "{text}");
        }
        assert!(
            places("a.png", None, &["//host/work".into()]).is_empty(),
            "a relative path in a network folder"
        );
        assert!(!is_network("/home/ana//a.png"));
    }

    #[test]
    fn what_is_no_path_has_no_place() {
        for text in ["", "a\nb.png", "/tmp/a\0.png"] {
            assert!(found(text).is_empty(), "{text:?}");
        }
        assert!(found(&"a".repeat(MAX_LENGTH + 1)).is_empty());
        assert!(places("~/a.png", None, &[]).is_empty());
    }

    #[test]
    fn the_files_the_kernel_makes_up_are_known() {
        assert!(is_of_the_kernel(Path::new("/proc/self/environ")));
        assert!(is_of_the_kernel(Path::new("/sys/kernel/x.txt")));
        assert!(!is_of_the_kernel(Path::new("/process/a.txt")));
    }
}
