//! Escape attempts against the real filesystem: `..`, absolute paths and symlinks pointing out
//! of the root. Nothing outside the root may be read, written, listed or changed.

use test_support::unix::symlink;

use files::{
    CreateFileCommand, DuplicateEntryCommand, FilesError, ListDirectoryQuery, MoveEntryCommand,
    ReadFileQuery, RenameEntryCommand, WriteFileCommand,
};

use crate::support::{Scratch, real};

fn escaping() -> Scratch {
    let scratch = Scratch::new();
    scratch.write("src/a.rs", "a");
    symlink(scratch.outside(), scratch.root().join("escape")).expect("dir link");
    symlink(
        scratch.outside().join("secret.txt"),
        scratch.root().join("secret-link"),
    )
    .expect("file link");
    scratch
}

fn outside<T: std::fmt::Debug>(result: Result<T, FilesError>, what: &str) {
    assert!(
        matches!(result, Err(FilesError::OutsideRoot(_))),
        "{what}: {result:?}"
    );
}

#[test]
fn reading_and_writing_outside_is_refused() {
    let scratch = escaping();
    let files = real().handlers;
    let secret = scratch.outside().join("secret.txt").display().to_string();
    for path in [
        "../outside/secret.txt",
        secret.as_str(),
        "escape/secret.txt",
        "secret-link",
        "src/../../outside/secret.txt",
    ] {
        outside(
            files.read_file.handle(ReadFileQuery {
                root: scratch.root_str(),
                path: path.to_owned(),
            }),
            &format!("read {path}"),
        );
        outside(
            files.write_file.handle(WriteFileCommand {
                root: scratch.root_str(),
                path: path.to_owned(),
                content: "pwned".to_owned(),
                expected_hash: String::new(),
                overwrite: true,
            }),
            &format!("write {path}"),
        );
    }
    assert!(scratch.secret_is_intact());
}

#[test]
fn listing_or_creating_outside_is_refused() {
    let scratch = escaping();
    let files = real().handlers;
    for path in ["..", "escape", "../outside"] {
        outside(
            files.list_directory.handle(ListDirectoryQuery {
                root: scratch.root_str(),
                path: path.to_owned(),
                show_hidden: true,
                show_ignored: true,
            }),
            &format!("list {path}"),
        );
        outside(
            files.create_file.handle(CreateFileCommand {
                root: scratch.root_str(),
                parent: path.to_owned(),
                name: "planted.txt".to_owned(),
            }),
            &format!("create in {path}"),
        );
    }
    assert!(scratch.secret_is_intact());
}

#[test]
fn changing_entries_outside_is_refused() {
    let scratch = escaping();
    let files = real().handlers;
    for path in ["../outside/secret.txt", "escape/secret.txt", "../outside"] {
        outside(
            files.rename_entry.handle(RenameEntryCommand {
                root: scratch.root_str(),
                path: path.to_owned(),
                new_name: "renamed".to_owned(),
            }),
            &format!("rename {path}"),
        );
        outside(
            files.move_entry.handle(MoveEntryCommand {
                root: scratch.root_str(),
                path: path.to_owned(),
                target_dir: "src".to_owned(),
            }),
            &format!("move {path}"),
        );
        outside(
            files.duplicate_entry.handle(DuplicateEntryCommand {
                root: scratch.root_str(),
                path: path.to_owned(),
            }),
            &format!("duplicate {path}"),
        );
    }
    for target in ["..", "escape"] {
        outside(
            files.move_entry.handle(MoveEntryCommand {
                root: scratch.root_str(),
                path: "src/a.rs".to_owned(),
                target_dir: target.to_owned(),
            }),
            &format!("move into {target}"),
        );
    }
    assert!(scratch.exists("src/a.rs"));
    assert!(scratch.secret_is_intact());
}

#[test]
fn a_root_reached_through_a_symlink_is_its_real_folder() {
    let scratch = escaping();
    let alias = scratch.path().join("alias");
    symlink(scratch.root(), &alias).expect("root link");

    let entries = real()
        .handlers
        .list_directory
        .handle(ListDirectoryQuery {
            root: alias.display().to_string(),
            path: String::new(),
            show_hidden: false,
            show_ignored: false,
        })
        .expect("listed");

    let src = entries.iter().find(|e| e.name == "src").expect("src");
    assert_eq!(src.path, scratch.at("src"));
}
