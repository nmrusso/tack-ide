use std::fs;
use test_support::unix::symlink;

use files::{
    CreateDirectoryCommand, CreateFileCommand, DuplicateEntryCommand, FilesError, MoveEntryCommand,
    RenameEntryCommand,
};

use crate::support::{Scratch, real};

#[test]
fn creates_files_and_folders_without_replacing_anything() {
    let scratch = Scratch::new();
    let files = real().handlers;

    files
        .create_directory
        .handle(CreateDirectoryCommand {
            root: scratch.root_str(),
            parent: String::new(),
            name: "src".to_owned(),
        })
        .expect("folder");
    let created = files
        .create_file
        .handle(CreateFileCommand {
            root: scratch.root_str(),
            parent: "src".to_owned(),
            name: "lib.rs".to_owned(),
        })
        .expect("file");
    assert_eq!(created.path, scratch.at("src/lib.rs"));
    assert_eq!(scratch.read("src/lib.rs").as_deref(), Some(""));

    scratch.write("src/lib.rs", "keep");
    let again = files.create_file.handle(CreateFileCommand {
        root: scratch.root_str(),
        parent: "src".to_owned(),
        name: "lib.rs".to_owned(),
    });
    assert!(matches!(again, Err(FilesError::AlreadyExists(_))));
    assert_eq!(scratch.read("src/lib.rs").as_deref(), Some("keep"));
}

#[test]
fn renames_and_moves_without_replacing_anything() {
    let scratch = Scratch::new();
    scratch.write("a.txt", "a");
    scratch.write("lib/b.txt", "b");
    scratch.write("lib/a.txt", "other");
    let files = real().handlers;

    let taken = files.move_entry.handle(MoveEntryCommand {
        root: scratch.root_str(),
        path: "a.txt".to_owned(),
        target_dir: "lib".to_owned(),
    });
    assert!(matches!(taken, Err(FilesError::AlreadyExists(_))));
    assert_eq!(scratch.read("lib/a.txt").as_deref(), Some("other"));

    files
        .rename_entry
        .handle(RenameEntryCommand {
            root: scratch.root_str(),
            path: "a.txt".to_owned(),
            new_name: "c.txt".to_owned(),
        })
        .expect("renamed");
    let moved = files
        .move_entry
        .handle(MoveEntryCommand {
            root: scratch.root_str(),
            path: scratch.at("c.txt"),
            target_dir: "lib".to_owned(),
        })
        .expect("moved");

    assert_eq!(moved.path, scratch.at("lib/c.txt"));
    assert_eq!(scratch.read("lib/c.txt").as_deref(), Some("a"));
    assert!(!scratch.exists("a.txt") && !scratch.exists("c.txt"));
}

#[test]
fn a_folder_cannot_move_into_itself() {
    let scratch = Scratch::new();
    scratch.write("src/ui/view.tsx", "v");

    let error = real()
        .handlers
        .move_entry
        .handle(MoveEntryCommand {
            root: scratch.root_str(),
            path: "src".to_owned(),
            target_dir: "src/ui".to_owned(),
        })
        .expect_err("refused");

    assert!(matches!(error, FilesError::MoveIntoItself { .. }));
    assert!(scratch.exists("src/ui/view.tsx"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn duplicates_folders_recursively_copying_symlinks_as_links() {
    let scratch = Scratch::new();
    scratch.write("lib/a.rs", "a");
    scratch.write("lib/nested/b.rs", "b");
    symlink(scratch.outside(), scratch.root().join("lib/out")).expect("link");
    let files = real().handlers;

    let copy = files
        .duplicate_entry
        .handle(DuplicateEntryCommand {
            root: scratch.root_str(),
            path: "lib".to_owned(),
        })
        .expect("copied");

    assert_eq!(copy.path, scratch.at("lib copy"));
    assert_eq!(scratch.read("lib copy/nested/b.rs").as_deref(), Some("b"));
    let link = scratch.root().join("lib copy/out");
    assert!(
        fs::symlink_metadata(&link)
            .expect("link")
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&link).expect("target"), scratch.outside());
    assert!(scratch.secret_is_intact());

    let file_copy = files
        .duplicate_entry
        .handle(DuplicateEntryCommand {
            root: scratch.root_str(),
            path: "lib/a.rs".to_owned(),
        })
        .expect("copied");
    assert_eq!(file_copy.path, scratch.at("lib/a copy.rs"));
    assert_eq!(scratch.read("lib/a copy.rs").as_deref(), Some("a"));
}

#[test]
fn a_folder_nested_without_end_is_not_duplicated() {
    let scratch = Scratch::new();
    scratch.write(&format!("deep/{}a.txt", "d/".repeat(210)), "a");

    let result = real()
        .handlers
        .duplicate_entry
        .handle(DuplicateEntryCommand {
            root: scratch.root_str(),
            path: "deep".to_owned(),
        });

    assert!(matches!(result, Err(FilesError::Io { .. })), "{result:?}");
}
