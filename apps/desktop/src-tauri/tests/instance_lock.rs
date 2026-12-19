//! One app per user: the second one finds the instance lock taken and leaves (the backstop of
//! `tauri-plugin-single-instance`, which focuses the first one's window).
//!
//! A test binary of its own (not in `app/`): a child forked by another test while a lock is held
//! inherits the lock's file handle and keeps the lock until it execs, so "free once the first one
//! quit" would fail now and then.

use std::fs;
use std::path::{Path, PathBuf};
use test_support::unix::PermissionsExt;

use tack_ide_lib::instance_lock::{InstanceLock, InstanceLockError, lock_path_in};
use test_support::scratch_dir;

#[test]
fn the_lock_is_a_file_of_the_app_folder_in_the_data_dir() {
    assert_eq!(
        lock_path_in(Path::new("/home/u/.local/share")),
        PathBuf::from("/home/u/.local/share/tack-ide/instance.lock")
    );
}

#[test]
fn a_second_instance_cannot_take_the_lock_until_the_first_releases_it() {
    let scratch = scratch_dir();
    let dir = scratch.path().to_path_buf();
    let path = lock_path_in(&dir);

    let first = InstanceLock::acquire(&path).expect("the first instance takes it");
    let second = InstanceLock::acquire(&path);

    assert!(
        matches!(&second, Err(InstanceLockError::HeldByAnotherInstance(held)) if held == &path),
        "{second:?}"
    );
    assert!(
        second
            .expect_err("held")
            .to_string()
            .contains("another Tack IDE is running"),
        "the log says why"
    );
    drop(first);
    let again = InstanceLock::acquire(&path).expect("free once the first one quit");
    drop(again);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn the_lock_and_the_folder_it_creates_are_private_to_the_user() {
    let scratch = scratch_dir();
    let path = lock_path_in(scratch.path());
    let mode = |path: &Path| fs::metadata(path).expect("metadata").permissions().mode() & 0o777;

    let _lock = InstanceLock::acquire(&path).expect("taken");

    assert_eq!(mode(&path), 0o600);
    assert_eq!(mode(path.parent().expect("folder")), 0o700);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Windows file semantics (sharing, locks, special files)"
)]
fn a_lock_file_left_by_a_crashed_instance_does_not_block_the_next_one() {
    let scratch = scratch_dir();
    let dir = scratch.path().to_path_buf();
    let path = lock_path_in(&dir);
    fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    fs::write(&path, "4242\n").expect("stale file");

    let lock = InstanceLock::acquire(&path).expect("a file nobody holds is free");

    assert_eq!(
        fs::read_to_string(&path).expect("readable"),
        format!("{}\n", std::process::id()),
        "it names the process holding it"
    );
    drop(lock);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Windows file semantics (sharing, locks, special files)"
)]
fn an_existing_lock_file_is_taken_without_being_created_or_rewritten() {
    let scratch = scratch_dir();
    let path = scratch.path().join("old-app").join("instance.lock");

    let missing = InstanceLock::acquire_existing(&path).expect("no file is not an error");

    assert!(missing.is_none());
    assert!(
        !scratch.path().join("old-app").exists(),
        "neither the file nor its folder is created"
    );

    fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    fs::write(&path, "4242\n").expect("an older build's lock file");
    let lock = InstanceLock::acquire_existing(&path).expect("nobody holds it");

    assert!(lock.is_some());
    assert_eq!(
        fs::read_to_string(&path).expect("readable"),
        "4242\n",
        "the file is left as it was"
    );
    drop(lock);
}

#[test]
fn an_existing_lock_file_held_by_another_instance_says_so() {
    let scratch = scratch_dir();
    let path = lock_path_in(scratch.path());
    let holder = InstanceLock::acquire(&path).expect("the other instance takes it");

    let taken = InstanceLock::acquire_existing(&path);

    assert!(
        matches!(&taken, Err(InstanceLockError::HeldByAnotherInstance(held)) if held == &path),
        "{taken:?}"
    );
    drop(holder);
    let free = InstanceLock::acquire_existing(&path).expect("free once the other one quit");
    assert!(free.is_some());
}
