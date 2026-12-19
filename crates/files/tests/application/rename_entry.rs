use files::{FilesError, RenameEntryCommand};

use crate::fakes::{ROOT, at, fixture};

fn rename(path: &str, new_name: &str) -> RenameEntryCommand {
    RenameEntryCommand {
        root: ROOT.to_owned(),
        path: path.to_owned(),
        new_name: new_name.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn renames_a_file_in_place() {
    let fixture = fixture();
    fixture.fs.dir(&at("src"));
    fixture.fs.file(&at("src/old.rs"), "x");

    let view = fixture
        .handlers
        .rename_entry
        .handle(rename("src/old.rs", "new.rs"))
        .expect("renamed");

    assert_eq!(view.path, at("src/new.rs"));
    assert!(!fixture.fs.exists(&at("src/old.rs")));
    assert_eq!(fixture.fs.content(&at("src/new.rs")).as_deref(), Some("x"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn renaming_a_folder_takes_its_content() {
    let fixture = fixture();
    fixture.fs.dir(&at("lib"));
    fixture.fs.file(&at("lib/a.rs"), "a");

    fixture
        .handlers
        .rename_entry
        .handle(rename("lib", "core"))
        .expect("renamed");

    assert_eq!(fixture.fs.content(&at("core/a.rs")).as_deref(), Some("a"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn never_replaces_an_existing_entry() {
    let fixture = fixture();
    fixture.fs.file(&at("a.txt"), "a");
    fixture.fs.file(&at("b.txt"), "b");

    assert!(matches!(
        fixture
            .handlers
            .rename_entry
            .handle(rename("a.txt", "b.txt")),
        Err(FilesError::AlreadyExists(_))
    ));
    assert_eq!(fixture.fs.content(&at("b.txt")).as_deref(), Some("b"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_same_name_is_a_no_op() {
    let fixture = fixture();
    fixture.fs.file(&at("a.txt"), "a");

    let view = fixture
        .handlers
        .rename_entry
        .handle(rename("a.txt", "a.txt"))
        .expect("unchanged");

    assert_eq!(view.path, at("a.txt"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_symlink_is_renamed_itself_not_its_target() {
    let fixture = fixture();
    fixture.fs.dir(&at("src"));
    fixture.fs.link(&at("current"), &at("src"));

    fixture
        .handlers
        .rename_entry
        .handle(rename("current", "latest"))
        .expect("renamed");

    assert!(fixture.fs.is_link(&at("latest")));
    assert!(fixture.fs.exists(&at("src")));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_new_name_cannot_be_a_path() {
    let fixture = fixture();
    fixture.fs.file(&at("a.txt"), "a");

    assert!(matches!(
        fixture
            .handlers
            .rename_entry
            .handle(rename("a.txt", "../../outside/a.txt")),
        Err(FilesError::InvalidName { .. })
    ));
    assert!(fixture.fs.exists(&at("a.txt")));
}
