//! Nothing outside the root can be read, written, listed or changed: not through `..`, not
//! through an absolute path, not through a symlink.

use files::{
    CreateFileCommand, DeleteEntryCommand, DuplicateEntryCommand, FilesError, ListDirectoryQuery,
    MoveEntryCommand, ReadFileQuery, RenameEntryCommand, WriteFileCommand,
};

use crate::fakes::{Fixture, ROOT, at, fixture};

fn guarded() -> Fixture {
    let fixture = fixture();
    fixture.fs.dir(&at("src"));
    fixture.fs.file(&at("src/a.rs"), "a");
    fixture.fs.link(&at("escape"), "/outside");
    fixture.fs.link(&at("secret-link"), "/outside/secret.txt");
    // A sibling whose name starts like the root's.
    fixture.fs.dir("/work/app-old");
    fixture.fs.file("/work/app-old/x.txt", "x");
    fixture
}

const ESCAPES: [&str; 6] = [
    "../../outside/secret.txt",
    "/outside/secret.txt",
    "escape/secret.txt",
    "secret-link",
    "/work/app-old/x.txt",
    "src/../../app-old/x.txt",
];

fn is_outside(result: Result<impl std::fmt::Debug, FilesError>) -> bool {
    matches!(result, Err(FilesError::OutsideRoot(_)))
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn files_outside_cannot_be_read_or_written() {
    let fixture = guarded();
    for path in ESCAPES {
        let read = fixture.handlers.read_file.handle(ReadFileQuery {
            root: ROOT.to_owned(),
            path: path.to_owned(),
        });
        assert!(is_outside(read), "read {path}");
        let write = fixture.handlers.write_file.handle(WriteFileCommand {
            root: ROOT.to_owned(),
            path: path.to_owned(),
            content: "pwned".to_owned(),
            expected_hash: String::new(),
            overwrite: true,
        });
        assert!(is_outside(write), "write {path}");
    }
    assert_eq!(
        fixture.fs.content("/outside/secret.txt").as_deref(),
        Some("secret")
    );
    assert!(fixture.fs.writes.lock().expect("lock").is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn folders_outside_cannot_be_listed_or_created_in() {
    let fixture = guarded();
    for path in ["..", "/outside", "escape", "../app-old"] {
        let list = fixture.handlers.list_directory.handle(ListDirectoryQuery {
            root: ROOT.to_owned(),
            path: path.to_owned(),
            show_hidden: true,
            show_ignored: true,
        });
        assert!(is_outside(list), "list {path}");
        let create = fixture.handlers.create_file.handle(CreateFileCommand {
            root: ROOT.to_owned(),
            parent: path.to_owned(),
            name: "x.txt".to_owned(),
        });
        assert!(is_outside(create), "create in {path}");
    }
    assert!(!fixture.fs.exists("/outside/x.txt"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn entries_outside_cannot_be_renamed_moved_duplicated_or_deleted() {
    let fixture = guarded();
    let before = fixture.fs.snapshot();
    for path in [
        "../../outside/secret.txt",
        "/outside/secret.txt",
        "escape/secret.txt",
        "/work/app-old/x.txt",
    ] {
        let rename = fixture.handlers.rename_entry.handle(RenameEntryCommand {
            root: ROOT.to_owned(),
            path: path.to_owned(),
            new_name: "y.txt".to_owned(),
        });
        assert!(is_outside(rename), "rename {path}");
        let moved = fixture.handlers.move_entry.handle(MoveEntryCommand {
            root: ROOT.to_owned(),
            path: path.to_owned(),
            target_dir: "src".to_owned(),
        });
        assert!(is_outside(moved), "move {path}");
        let duplicated = fixture
            .handlers
            .duplicate_entry
            .handle(DuplicateEntryCommand {
                root: ROOT.to_owned(),
                path: path.to_owned(),
            });
        assert!(is_outside(duplicated), "duplicate {path}");
        let deleted = fixture.handlers.delete_entry.handle(DeleteEntryCommand {
            root: ROOT.to_owned(),
            path: path.to_owned(),
        });
        assert!(is_outside(deleted), "delete {path}");
    }
    assert_eq!(fixture.fs.snapshot(), before);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn nothing_can_be_moved_out_of_the_root() {
    let fixture = guarded();
    for target in ["..", "/outside", "escape", "/work/app-old"] {
        let moved = fixture.handlers.move_entry.handle(MoveEntryCommand {
            root: ROOT.to_owned(),
            path: "src/a.rs".to_owned(),
            target_dir: target.to_owned(),
        });
        assert!(is_outside(moved), "move into {target}");
    }
    assert!(fixture.fs.exists(&at("src/a.rs")));
}
