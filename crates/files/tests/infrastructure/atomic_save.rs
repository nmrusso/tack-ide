//! Saving through `WriteFile` replaces the file atomically: a failed save leaves the original
//! bytes, and a successful one keeps its mode, its symlink and the watcher's single change. A
//! file a replacement cannot stand in for (another user's, or one with hard links) is written
//! in place instead, so it keeps its inode: its owner, its links and its extended attributes.
//!
//! The failures an unprivileged user meets (a read-only folder or file, another user's file) are
//! injected (`SaveFault`): a privileged run would not meet them, and must not skip them. Which
//! ownership leads to which write is `SaveStrategy`'s, checked on its own (`save_strategy`).

use std::fs::{self, Permissions};
use std::path::Path;
use std::sync::Arc;
use test_support::unix::{MetadataExt, PermissionsExt};

use files::wiring::SaveFault;
use files::{FileSystem, FilesError, WatchRootCommand, WriteFileCommand};

use crate::support::{SETTLE, Scratch, changed_paths, no_environment, real};

/// Saves `content` over `path` (the user's explicit overwrite: the version check is not the
/// subject here).
fn save(scratch: &Scratch, path: &str, content: &str) -> Result<(), FilesError> {
    real()
        .handlers
        .write_file
        .handle(WriteFileCommand {
            root: scratch.root_str(),
            path: path.to_owned(),
            content: content.to_owned(),
            expected_hash: String::new(),
            overwrite: true,
        })
        .map(|_version| ())
}

fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("listing")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).expect("metadata").permissions().mode() & 0o7777
}

/// The production file system, its saves meeting `fault`.
fn failing(fault: SaveFault) -> Arc<dyn FileSystem> {
    files::wiring::file_system_with_save_fault(no_environment(), fault)
}

fn inode(path: &Path) -> u64 {
    fs::metadata(path).expect("metadata").ino()
}

#[test]
fn a_save_that_cannot_create_its_temp_file_fails_and_leaves_the_file_intact() {
    let scratch = Scratch::new();
    scratch.write("notes/a.txt", "original");
    let notes = scratch.root().join("notes");

    let result = failing(SaveFault::CreateTemp).write(&notes.join("a.txt"), b"half-written");

    assert!(matches!(result, Err(FilesError::Io { .. })), "{result:?}");
    assert_eq!(scratch.read("notes/a.txt").as_deref(), Some("original"));
    assert_eq!(names_in(&notes), ["a.txt"]);
}

#[test]
fn a_save_leaves_no_temporary_file_behind() {
    let scratch = Scratch::new();
    scratch.write("notes/a.txt", "original");

    save(&scratch, "notes/a.txt", "new").expect("saved");

    assert_eq!(scratch.read("notes/a.txt").as_deref(), Some("new"));
    assert_eq!(names_in(&scratch.root().join("notes")), ["a.txt"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_save_keeps_the_file_mode() {
    let scratch = Scratch::new();
    scratch.write("a.sh", "echo 1\n");
    let file = scratch.root().join("a.sh");
    fs::set_permissions(&file, Permissions::from_mode(0o640)).expect("chmod");

    save(&scratch, "a.sh", "echo 2\n").expect("saved");

    assert_eq!(scratch.read("a.sh").as_deref(), Some("echo 2\n"));
    assert_eq!(mode(&file), 0o640);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_read_only_file_is_still_refused_and_unchanged() {
    let scratch = Scratch::new();
    scratch.write("locked.txt", "original");
    let file = scratch.root().join("locked.txt");
    fs::set_permissions(&file, Permissions::from_mode(0o444)).expect("chmod");

    let result = failing(SaveFault::OpenTarget).write(&file, b"new");

    assert!(matches!(result, Err(FilesError::Io { .. })), "{result:?}");
    assert_eq!(scratch.read("locked.txt").as_deref(), Some("original"));
    assert_eq!(mode(&file), 0o444);
    assert_eq!(names_in(&scratch.root()), ["locked.txt"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn an_own_file_is_replaced_by_a_new_one() {
    let scratch = Scratch::new();
    scratch.write("notes/a.txt", "original");
    let file = scratch.root().join("notes/a.txt");
    let before = inode(&file);

    save(&scratch, "notes/a.txt", "new").expect("saved");

    assert_eq!(scratch.read("notes/a.txt").as_deref(), Some("new"));
    assert_ne!(inode(&file), before, "not replaced atomically");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_file_with_hard_links_is_written_in_place_and_keeps_them() {
    let scratch = Scratch::new();
    scratch.write("notes/a.txt", "original");
    let file = scratch.root().join("notes/a.txt");
    let link = scratch.root().join("notes/b.txt");
    fs::hard_link(&file, &link).expect("hard link");
    let before = inode(&file);

    save(&scratch, "notes/a.txt", "new").expect("saved");

    assert_eq!(scratch.read("notes/b.txt").as_deref(), Some("new"));
    assert_eq!(inode(&file), before);
    assert_eq!(fs::metadata(&file).expect("metadata").nlink(), 2);
    assert_eq!(names_in(&scratch.root().join("notes")), ["a.txt", "b.txt"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn another_users_file_is_written_in_place_and_keeps_its_owner() {
    let scratch = Scratch::new();
    scratch.write("notes/a.txt", "original");
    let file = scratch.root().join("notes/a.txt");
    fs::set_permissions(&file, Permissions::from_mode(0o664)).expect("chmod");
    let before = fs::metadata(&file).expect("metadata");

    failing(SaveFault::ForeignOwner)
        .write(&file, b"new")
        .expect("saved");

    let after = fs::metadata(&file).expect("metadata");
    assert_eq!(scratch.read("notes/a.txt").as_deref(), Some("new"));
    assert_eq!(after.ino(), before.ino());
    assert_eq!((after.uid(), after.gid()), (before.uid(), before.gid()));
    assert_eq!(mode(&file), 0o664);
    assert_eq!(names_in(&scratch.root().join("notes")), ["a.txt"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn saving_through_a_symlink_keeps_the_link_and_updates_its_target() {
    let scratch = Scratch::new();
    scratch.write("real/a.txt", "original");
    let link = scratch.root().join("link.txt");
    test_support::unix::symlink("real/a.txt", &link).expect("symlink");

    save(&scratch, "link.txt", "new").expect("saved");

    assert!(
        fs::symlink_metadata(&link)
            .expect("link")
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        fs::read_link(&link).expect("link target"),
        Path::new("real/a.txt")
    );
    assert_eq!(scratch.read("real/a.txt").as_deref(), Some("new"));
    assert_eq!(names_in(&scratch.root().join("real")), ["a.txt"]);
}

#[test]
fn the_watcher_reports_a_saved_file_exactly_once() {
    let scratch = Scratch::new();
    scratch.write("src/a.rs", "fn a() {}\n");
    let mut real = real();
    real.handlers
        .watch_root
        .handle(WatchRootCommand {
            root: scratch.root_str(),
        })
        .expect("watching");

    real.handlers
        .write_file
        .handle(WriteFileCommand {
            root: scratch.root_str(),
            path: "src/a.rs".to_owned(),
            content: "fn b() {}\n".to_owned(),
            expected_hash: String::new(),
            overwrite: true,
        })
        .expect("saved");
    let target = scratch.root().join("src/a.rs");
    let mut paths = changed_paths(&mut real.changes, test_support::TIMEOUT, |paths| {
        paths.contains(&target)
    });
    // Any later burst the save caused is published by then.
    paths.extend(changed_paths(&mut real.changes, SETTLE, |_| false));

    let reported = paths.iter().filter(|path| **path == target).count();
    assert_eq!(reported, 1, "{paths:?}");
}
