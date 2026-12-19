use files::{FilesError, ListDirectoryQuery};
use serde_json::json;

use crate::fakes::{ROOT, at, fixture};

fn list(path: &str, show_hidden: bool, show_ignored: bool) -> ListDirectoryQuery {
    ListDirectoryQuery {
        root: ROOT.to_owned(),
        path: path.to_owned(),
        show_hidden,
        show_ignored,
    }
}

fn populated() -> crate::fakes::Fixture {
    let fixture = fixture();
    fixture.fs.dir(&at("src"));
    fixture.fs.file(&at("src/main.rs"), "fn main() {}");
    fixture.fs.dir(&at("target"));
    fixture.fs.ignore(&at("target"));
    fixture.fs.file(&at(".env"), "KEY=1");
    fixture.fs.file(&at("README.md"), "# app");
    fixture.fs.file(&at("build.log"), "log");
    fixture.fs.ignore(&at("build.log"));
    fixture.fs.dir(&at("Docs"));
    fixture
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_one_level_folders_first_without_hidden_or_ignored_entries() {
    let fixture = populated();

    let entries = fixture
        .handlers
        .list_directory
        .handle(list("", false, false))
        .expect("listed");

    let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["Docs", "src", "README.md"]);
    let src = &entries[1];
    assert_eq!(src.path, at("src"));
    assert_eq!(
        serde_json::to_value(src.kind).expect("json"),
        json!("directory")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn hidden_and_ignored_entries_show_when_toggled_and_are_flagged() {
    let fixture = populated();

    let entries = fixture
        .handlers
        .list_directory
        .handle(list("", true, true))
        .expect("listed");

    let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(
        names,
        ["Docs", "src", "target", ".env", "build.log", "README.md"]
    );
    let env = entries.iter().find(|e| e.name == ".env").expect(".env");
    assert!(env.hidden && !env.ignored);
    let target = entries.iter().find(|e| e.name == "target").expect("target");
    assert!(target.ignored && !target.hidden);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_a_subfolder_given_relative_or_absolute() {
    let fixture = populated();

    let relative = fixture
        .handlers
        .list_directory
        .handle(list("src", false, false))
        .expect("listed");
    let absolute = fixture
        .handlers
        .list_directory
        .handle(list(&at("src"), false, false))
        .expect("listed");

    assert_eq!(relative, absolute);
    assert_eq!(relative.len(), 1);
    assert_eq!(relative[0].name, "main.rs");
    assert_eq!(relative[0].size, 12);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn symlinks_are_flagged_and_typed_by_their_target() {
    let fixture = populated();
    fixture.fs.link(&at("current"), &at("src"));
    fixture.fs.link(&at("escape"), "/outside");

    let entries = fixture
        .handlers
        .list_directory
        .handle(list("", false, false))
        .expect("listed");

    let current = entries.iter().find(|e| e.name == "current").expect("link");
    assert!(current.symlink);
    assert_eq!(
        serde_json::to_value(current.kind).expect("json"),
        json!("directory")
    );
    // Listed (it is an entry of the root), but it cannot be opened: see path_safety.
    assert!(entries.iter().any(|e| e.name == "escape"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_file_is_not_a_folder_to_list() {
    let fixture = populated();

    let error = fixture
        .handlers
        .list_directory
        .handle(list("README.md", false, false))
        .expect_err("not a folder");

    assert_eq!(error, FilesError::NotADirectory("README.md".to_owned()));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_root_must_be_an_existing_absolute_folder() {
    let fixture = populated();
    let mut query = list("", false, false);

    query.root = "relative/app".to_owned();
    assert_eq!(
        fixture.handlers.list_directory.handle(query.clone()),
        Err(FilesError::RelativeRoot("relative/app".to_owned()))
    );

    query.root = "/nowhere".to_owned();
    assert!(matches!(
        fixture.handlers.list_directory.handle(query.clone()),
        Err(FilesError::NotFound(_))
    ));

    query.root = at("README.md");
    assert!(matches!(
        fixture.handlers.list_directory.handle(query),
        Err(FilesError::NotADirectory(_))
    ));
}
