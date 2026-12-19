use files::{DuplicateEntryCommand, FilesError};

use crate::fakes::{ROOT, at, fixture};

fn duplicate(path: &str) -> DuplicateEntryCommand {
    DuplicateEntryCommand {
        root: ROOT.to_owned(),
        path: path.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn copies_a_file_next_to_itself_with_a_copy_name() {
    let fixture = fixture();
    fixture.fs.file(&at("a.txt"), "a");

    let first = fixture
        .handlers
        .duplicate_entry
        .handle(duplicate("a.txt"))
        .expect("copied");
    let second = fixture
        .handlers
        .duplicate_entry
        .handle(duplicate("a.txt"))
        .expect("copied");

    assert_eq!(first.path, at("a copy.txt"));
    assert_eq!(second.path, at("a copy 2.txt"));
    assert_eq!(
        fixture.fs.content(&at("a copy 2.txt")).as_deref(),
        Some("a")
    );
    assert_eq!(fixture.fs.content(&at("a.txt")).as_deref(), Some("a"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn copies_a_folder_with_its_content() {
    let fixture = fixture();
    fixture.fs.dir(&at("lib.d"));
    fixture.fs.file(&at("lib.d/x.rs"), "x");

    let view = fixture
        .handlers
        .duplicate_entry
        .handle(duplicate("lib.d"))
        .expect("copied");

    assert_eq!(view.path, at("lib.d copy"));
    assert_eq!(
        fixture.fs.content(&at("lib.d copy/x.rs")).as_deref(),
        Some("x")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_root_cannot_be_duplicated() {
    let fixture = fixture();

    assert_eq!(
        fixture.handlers.duplicate_entry.handle(duplicate("")),
        Err(FilesError::RootNotModifiable(String::new()))
    );
}
