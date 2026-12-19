use std::path::{Path, PathBuf};

use shared::{AbsolutePath, PathError, RelativePath};

fn relative(text: &str) -> Result<String, PathError> {
    RelativePath::parse(text).map(|path| path.as_str().to_owned())
}

fn absolute(text: &str) -> Result<PathBuf, PathError> {
    AbsolutePath::parse(text).map(AbsolutePath::into_path_buf)
}

#[test]
fn a_relative_path_drops_dots_and_empty_components() {
    assert_eq!(relative("a/./b").as_deref(), Ok("a/b"));
    assert_eq!(relative("./a//b/./c.md").as_deref(), Ok("a/b/c.md"));
    assert_eq!(relative("apps/web/").as_deref(), Ok("apps/web"));
}

#[test]
fn an_empty_relative_path_is_the_root() {
    for text in ["", ".", "./", ".//./"] {
        let path = RelativePath::parse(text).expect("the root");
        assert!(path.is_root(), "{text:?} is not the root");
        assert_eq!(path, RelativePath::root());
    }
    assert!(!RelativePath::parse("a").expect("valid").is_root());
}

#[test]
fn a_relative_path_never_leaves_its_root() {
    for text in ["..", "../other", "a/..", "apps/../../x", "a/./../b"] {
        assert_eq!(relative(text), Err(PathError::ParentDir), "{text:?}");
    }
}

#[test]
fn a_relative_path_is_never_absolute() {
    for text in ["/", "/etc/passwd", "\\x", "C:\\x", "c:/x"] {
        assert_eq!(relative(text), Err(PathError::NotRelative), "{text:?}");
    }
    let colon = if cfg!(windows) {
        Err(PathError::NotRelative)
    } else {
        Ok("docs/a:b.md".to_owned())
    };
    assert_eq!(
        relative("docs/a:b.md"),
        colon,
        "a stream or a drive on Windows"
    );
}

#[test]
fn on_windows_a_backslash_separates_and_never_climbs() {
    let (climbs, nested) = (relative("a\\..\\..\\x"), relative("src\\ui\\main.rs"));
    if cfg!(windows) {
        assert_eq!(climbs, Err(PathError::ParentDir));
        assert_eq!(nested.as_deref(), Ok("src/ui/main.rs"));
        assert_eq!(relative("x/C:/y"), Err(PathError::NotRelative));
    } else {
        assert_eq!(climbs.as_deref(), Ok("a\\..\\..\\x"), "a file name on Unix");
        assert_eq!(nested.as_deref(), Ok("src\\ui\\main.rs"));
    }
}

#[test]
fn control_characters_are_refused_in_both() {
    for text in ["a\nb", "a\0b", "\tx", "x\u{7f}"] {
        assert_eq!(relative(text), Err(PathError::ControlCharacter), "{text:?}");
        let rooted = format!("/{text}");
        assert_eq!(
            absolute(&rooted),
            Err(PathError::ControlCharacter),
            "{rooted:?}"
        );
    }
}

#[test]
fn a_relative_path_resolves_inside_its_root() {
    let root = Path::new("/work/app");
    assert_eq!(RelativePath::root().resolve(root), root);
    assert_eq!(
        RelativePath::parse("./apps/web/")
            .expect("valid")
            .resolve(root),
        Path::new("/work/app/apps/web")
    );
}

#[test]
fn a_relative_path_lists_its_components() {
    let path = RelativePath::parse(".CHANGELOG/T-1/PLAN.md").expect("valid");
    assert_eq!(
        path.components().collect::<Vec<_>>(),
        [".CHANGELOG", "T-1", "PLAN.md"]
    );
    assert_eq!(RelativePath::root().components().count(), 0);
    assert_eq!(path.to_string(), ".CHANGELOG/T-1/PLAN.md");
}

/// `/work/app` on Unix, `C:\work\app` on Windows (a path without a drive is not absolute there).
fn native(unix: &str) -> String {
    if cfg!(windows) {
        format!("C:{}", unix.replace('/', "\\"))
    } else {
        unix.to_owned()
    }
}

#[test]
fn spellings_of_one_worktree_key_the_same() {
    let key = absolute(&native("/work/app")).expect("valid");
    for text in ["/work/app/", "/work/./app", "/work//app", "/work/app/./"] {
        let path = absolute(&native(text)).expect("valid");
        assert_eq!(path, key, "{text:?}");
        assert_eq!(
            path.to_str(),
            Some(native("/work/app").as_str()),
            "{text:?}"
        );
    }
    assert_eq!(absolute(&native("/")), Ok(PathBuf::from(native("/"))));
}

#[test]
#[cfg_attr(
    not(windows),
    ignore = "Windows only: drives, `\\\\?\\` and `\\` separators"
)]
fn on_windows_every_spelling_of_a_drive_path_keys_the_same() {
    let key = absolute(r"C:\work\app").expect("valid");
    for text in [
        "c:/work/app",
        r"c:\work\app\",
        r"\\?\C:\work\app",
        "C:/work//./app/",
    ] {
        assert_eq!(absolute(text), Ok(key.clone()), "{text:?}");
    }
    assert_eq!(key.to_str(), Some(r"C:\work\app"));
    for text in [r"\work\app", "/work/app", "C:work"] {
        assert_eq!(absolute(text), Err(PathError::NotAbsolute), "{text:?}");
    }
}

#[test]
fn a_relative_path_resolves_with_the_systems_separators() {
    let root = PathBuf::from(native("/work/app"));
    let path = RelativePath::parse("src/ui/main.rs").expect("valid");
    assert_eq!(
        path.resolve(&root).to_str(),
        Some(native("/work/app/src/ui/main.rs").as_str())
    );
}

#[test]
fn an_absolute_path_must_be_absolute() {
    for text in ["", "relative/app", "./app", "~/app"] {
        assert_eq!(absolute(text), Err(PathError::NotAbsolute), "{text:?}");
    }
}

#[test]
fn an_absolute_path_never_climbs() {
    for text in ["/work/..", "/work/../etc", "/.."] {
        assert_eq!(
            absolute(&native(text)),
            Err(PathError::ParentDir),
            "{text:?}"
        );
    }
}

#[test]
fn an_absolute_path_is_a_path() {
    let path = AbsolutePath::parse(&native("/work/app/")).expect("valid");
    let expected = PathBuf::from(native("/work/app"));
    assert_eq!(path.as_path(), expected);
    assert_eq!(AsRef::<Path>::as_ref(&path), expected);
    assert_eq!(PathBuf::from(path), expected);
}
