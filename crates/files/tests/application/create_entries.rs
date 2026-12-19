use files::{CreateDirectoryCommand, CreateFileCommand, FilesError};
use serde_json::json;

use crate::fakes::{ROOT, at, fixture};

fn new_file(parent: &str, name: &str) -> CreateFileCommand {
    CreateFileCommand {
        root: ROOT.to_owned(),
        parent: parent.to_owned(),
        name: name.to_owned(),
    }
}

fn new_dir(parent: &str, name: &str) -> CreateDirectoryCommand {
    CreateDirectoryCommand {
        root: ROOT.to_owned(),
        parent: parent.to_owned(),
        name: name.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn creates_an_empty_file_in_a_folder() {
    let fixture = fixture();
    fixture.fs.dir(&at("src"));

    let view = fixture
        .handlers
        .create_file
        .handle(new_file("src", "lib.rs"))
        .expect("created");

    assert_eq!(view.path, at("src/lib.rs"));
    assert_eq!(view.name, "lib.rs");
    assert_eq!(
        serde_json::to_value(view.kind).expect("json"),
        json!("file")
    );
    assert_eq!(fixture.fs.content(&at("src/lib.rs")).as_deref(), Some(""));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn creates_a_folder_at_the_root() {
    let fixture = fixture();

    let view = fixture
        .handlers
        .create_directory
        .handle(new_dir("", "docs"))
        .expect("created");

    assert_eq!(view.path, at("docs"));
    assert_eq!(
        serde_json::to_value(view.kind).expect("json"),
        json!("directory")
    );
    assert!(fixture.fs.exists(&at("docs")));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn never_replaces_an_existing_entry() {
    let fixture = fixture();
    fixture.fs.file(&at("a.txt"), "keep me");

    assert!(matches!(
        fixture.handlers.create_file.handle(new_file("", "a.txt")),
        Err(FilesError::AlreadyExists(_))
    ));
    assert!(matches!(
        fixture
            .handlers
            .create_directory
            .handle(new_dir("", "a.txt")),
        Err(FilesError::AlreadyExists(_))
    ));
    assert_eq!(fixture.fs.content(&at("a.txt")).as_deref(), Some("keep me"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn names_must_be_one_component() {
    let fixture = fixture();
    let before = fixture.fs.snapshot();

    for bad in ["", "..", "a/b", "../../outside/x"] {
        assert!(
            matches!(
                fixture.handlers.create_file.handle(new_file("", bad)),
                Err(FilesError::InvalidName { .. })
            ),
            "{bad:?}"
        );
    }
    assert_eq!(fixture.fs.snapshot(), before);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_parent_must_be_a_folder() {
    let fixture = fixture();
    fixture.fs.file(&at("a.txt"), "");

    assert!(matches!(
        fixture.handlers.create_file.handle(new_file("a.txt", "b")),
        Err(FilesError::NotADirectory(_))
    ));
    assert!(matches!(
        fixture
            .handlers
            .create_file
            .handle(new_file("missing", "b")),
        Err(FilesError::NotFound(_))
    ));
}
