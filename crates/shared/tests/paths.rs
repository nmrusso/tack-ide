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
    assert_eq!(relative("docs/a:b.md").as_deref(), Ok("docs/a:b.md"));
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

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn spellings_of_one_worktree_key_the_same() {
    let key = absolute("/work/app").expect("valid");
    for text in ["/work/app/", "/work/./app", "/work//app", "//work/app/./"] {
        let path = absolute(text).expect("valid");
        assert_eq!(path, key, "{text:?}");
        assert_eq!(path.to_str(), Some("/work/app"), "{text:?}");
    }
    assert_eq!(absolute("/").as_deref(), Ok(Path::new("/")));
}

#[test]
fn an_absolute_path_must_be_absolute() {
    for text in ["", "relative/app", "./app", "~/app"] {
        assert_eq!(absolute(text), Err(PathError::NotAbsolute), "{text:?}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_absolute_path_never_climbs() {
    for text in ["/work/..", "/work/../etc", "/.."] {
        assert_eq!(absolute(text), Err(PathError::ParentDir), "{text:?}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_absolute_path_is_a_path() {
    let path = AbsolutePath::parse("/work/app/").expect("valid");
    assert_eq!(path.as_path(), Path::new("/work/app"));
    assert_eq!(AsRef::<Path>::as_ref(&path), Path::new("/work/app"));
    assert_eq!(PathBuf::from(path), PathBuf::from("/work/app"));
}
