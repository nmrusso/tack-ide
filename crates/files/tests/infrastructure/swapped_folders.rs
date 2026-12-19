//! Another process that can only write inside the root swaps a folder for a symlink pointing out
//! of it, after the path was checked and while the operation runs. The operation fails or stays
//! in the folder it had opened: nothing outside the root is read, created, changed or removed.
//!
//! The swap happens at a named step (`OperationStep`), so every run meets the race.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use test_support::unix::{PermissionsExt, symlink};

use files::wiring::{FileHandlers, OperationStep};
use files::{
    CreateDirectoryCommand, CreateFileCommand, DuplicateEntryCommand, FilesError, MoveEntryCommand,
    ReadFileQuery, RenameEntryCommand, WriteFileCommand,
};

use crate::support::{RecordingRevealer, Scratch, WINDOWS, no_environment, real};

/// The production handlers; `action` runs once, the `nth` time (from 1) `step` is reached.
fn acting_at(
    step: OperationStep,
    nth: usize,
    action: impl Fn() + Send + Sync + 'static,
) -> FileHandlers {
    let seen = AtomicUsize::new(0);
    FileHandlers::with_step_hook(
        Arc::new(RecordingRevealer::default()),
        WINDOWS,
        no_environment(),
        move |reached| {
            if reached == step && seen.fetch_add(1, Ordering::SeqCst) + 1 == nth {
                action();
            }
        },
    )
}

/// `folder` (under the root) becomes `.moved`, and a symlink to the outside folder takes its
/// name: renames and links inside the root, nothing else.
fn swap(scratch: &Scratch, folder: &str) -> impl Fn() + Send + Sync + use<> {
    let (root, outside) = (scratch.root(), scratch.outside());
    let folder = root.join(folder);
    move || {
        fs::rename(&folder, root.join(".moved")).expect("moved aside");
        symlink(&outside, &folder).expect("swapped");
    }
}

/// Every entry outside the root: its content, or what it is.
fn outside(scratch: &Scratch) -> BTreeMap<PathBuf, String> {
    fn walk(dir: &Path, seen: &mut BTreeMap<PathBuf, String>) {
        for entry in fs::read_dir(dir).expect("listing") {
            let path = entry.expect("entry").path();
            let is_dir = fs::symlink_metadata(&path).expect("metadata").is_dir();
            if is_dir {
                walk(&path, seen);
            }
            let content = fs::read_to_string(&path).unwrap_or_default();
            seen.insert(path, content);
        }
    }
    let mut seen = BTreeMap::new();
    walk(&scratch.outside(), &mut seen);
    seen
}

/// A root with `cfg/settings`, and a file of the same name outside it.
fn with_settings() -> Scratch {
    let scratch = Scratch::new();
    scratch.write("cfg/settings", "inside");
    fs::write(scratch.outside().join("settings"), "outside").expect("victim");
    scratch
}

/// Saves `cfg/settings` as the editor does, over the version it read.
fn save(files: &FileHandlers, scratch: &Scratch) -> Result<(), FilesError> {
    let read = real()
        .handlers
        .read_file
        .handle(ReadFileQuery {
            root: scratch.root_str(),
            path: "cfg/settings".to_owned(),
        })
        .expect("read");
    let read = serde_json::to_value(read).expect("json");
    files
        .write_file
        .handle(WriteFileCommand {
            root: scratch.root_str(),
            path: "cfg/settings".to_owned(),
            content: "editor".to_owned(),
            expected_hash: read["version"]["hash"].as_str().expect("hash").to_owned(),
            overwrite: false,
        })
        .map(|_version| ())
}

fn duplicate(files: &FileHandlers, scratch: &Scratch, path: &str) -> Result<(), FilesError> {
    files
        .duplicate_entry
        .handle(DuplicateEntryCommand {
            root: scratch.root_str(),
            path: path.to_owned(),
        })
        .map(|_copy| ())
}

#[test]
fn a_save_never_follows_a_folder_swapped_after_the_version_check() {
    let scratch = with_settings();
    let before = outside(&scratch);
    // The first checked path is the version check's read, the second the write's.
    let files = acting_at(OperationStep::PathChecked, 2, swap(&scratch, "cfg"));

    let result = save(&files, &scratch);

    assert!(result.is_err(), "{result:?}");
    assert_eq!(outside(&scratch), before);
    assert_eq!(scratch.read(".moved/settings").as_deref(), Some("inside"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: Windows refuses to move a folder the operation holds open, so the swap this test makes cannot happen there"
)]
fn a_save_stays_in_the_folder_it_opened() {
    let scratch = with_settings();
    let before = outside(&scratch);
    let files = acting_at(OperationStep::FolderOpened, 2, swap(&scratch, "cfg"));

    save(&files, &scratch).expect("saved where it was opened");

    assert_eq!(outside(&scratch), before);
    assert_eq!(scratch.read(".moved/settings").as_deref(), Some("editor"));
    let left = fs::read_dir(scratch.root().join(".moved")).expect("listing");
    assert_eq!(left.count(), 1, "a temporary file was left behind");
}

#[test]
fn a_save_never_follows_a_file_swapped_for_a_link() {
    let scratch = with_settings();
    let before = outside(&scratch);
    let (file, victim) = (
        scratch.root().join("cfg/settings"),
        scratch.outside().join("settings"),
    );
    let files = acting_at(OperationStep::PathChecked, 2, move || {
        fs::remove_file(&file).expect("removed");
        symlink(&victim, &file).expect("swapped");
    });

    let result = save(&files, &scratch);

    assert!(result.is_err(), "{result:?}");
    assert_eq!(outside(&scratch), before);
}

#[test]
fn a_read_never_follows_a_swapped_folder() {
    let scratch = with_settings();
    let files = acting_at(OperationStep::PathChecked, 1, swap(&scratch, "cfg"));

    let result = files.read_file.handle(ReadFileQuery {
        root: scratch.root_str(),
        path: "cfg/settings".to_owned(),
    });

    assert!(result.is_err(), "read outside the root: {result:?}");
}

#[test]
fn nothing_is_created_in_a_swapped_folder() {
    for create_folder in [false, true] {
        let scratch = with_settings();
        let before = outside(&scratch);
        let files = acting_at(OperationStep::PathChecked, 1, swap(&scratch, "cfg"));
        let (root, parent, name) = (scratch.root_str(), "cfg".to_owned(), "planted".to_owned());

        let result = if create_folder {
            files
                .create_directory
                .handle(CreateDirectoryCommand { root, parent, name })
        } else {
            files
                .create_file
                .handle(CreateFileCommand { root, parent, name })
        };

        assert!(result.is_err(), "{result:?}");
        assert_eq!(outside(&scratch), before);
    }
}

#[test]
fn a_rename_never_follows_a_swapped_folder() {
    let scratch = with_settings();
    let before = outside(&scratch);
    let files = acting_at(OperationStep::PathChecked, 1, swap(&scratch, "cfg"));

    let result = files.rename_entry.handle(RenameEntryCommand {
        root: scratch.root_str(),
        path: "cfg/settings".to_owned(),
        new_name: "renamed".to_owned(),
    });

    assert!(result.is_err(), "{result:?}");
    assert_eq!(outside(&scratch), before);
    assert!(scratch.exists(".moved/settings"));
}

#[test]
fn a_move_follows_neither_a_swapped_source_nor_a_swapped_target() {
    for swapped in ["cfg", "lib"] {
        let scratch = with_settings();
        scratch.write("lib/a.rs", "a");
        // The target's name must be free outside too, or the move would be refused for that.
        fs::rename(
            scratch.outside().join("settings"),
            scratch.outside().join(if swapped == "cfg" {
                "settings"
            } else {
                "other"
            }),
        )
        .expect("victim");
        let before = outside(&scratch);
        let files = acting_at(OperationStep::PathChecked, 1, swap(&scratch, swapped));

        let result = files.move_entry.handle(MoveEntryCommand {
            root: scratch.root_str(),
            path: "cfg/settings".to_owned(),
            target_dir: "lib".to_owned(),
        });

        assert!(result.is_err(), "{swapped}: {result:?}");
        assert_eq!(outside(&scratch), before, "{swapped}");
    }
}

#[test]
fn a_rename_never_replaces_an_entry_that_appears_meanwhile() {
    let scratch = with_settings();
    let taken = scratch.root().join("cfg/renamed");
    let files = acting_at(OperationStep::FolderOpened, 1, move || {
        fs::write(&taken, "agent").expect("written");
    });

    let result = files.rename_entry.handle(RenameEntryCommand {
        root: scratch.root_str(),
        path: "cfg/settings".to_owned(),
        new_name: "renamed".to_owned(),
    });

    assert!(
        matches!(result, Err(FilesError::AlreadyExists(_))),
        "{result:?}"
    );
    assert_eq!(scratch.read("cfg/renamed").as_deref(), Some("agent"));
    assert_eq!(scratch.read("cfg/settings").as_deref(), Some("inside"));
}

#[test]
fn a_duplicate_never_follows_its_swapped_parent_folder() {
    let scratch = with_settings();
    let before = outside(&scratch);
    let files = acting_at(OperationStep::PathChecked, 1, swap(&scratch, "cfg"));

    let result = duplicate(&files, &scratch, "cfg/settings");

    assert!(result.is_err(), "{result:?}");
    assert_eq!(outside(&scratch), before);
}

#[test]
fn a_duplicate_never_follows_the_copy_swapped_as_it_is_created() {
    let scratch = Scratch::new();
    scratch.write("pkg/a.txt", "a");
    scratch.write("pkg/nested/b.txt", "b");
    let before = outside(&scratch);
    let files = acting_at(OperationStep::FolderCreated, 1, swap(&scratch, "pkg copy"));

    let result = duplicate(&files, &scratch, "pkg");

    assert!(result.is_err(), "{result:?}");
    assert_eq!(outside(&scratch), before);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: Windows refuses to move a folder the operation holds open, so the swap this test makes cannot happen there"
)]
fn a_duplicate_stays_in_the_copy_it_opened() {
    let scratch = Scratch::new();
    scratch.write("pkg/nested/b.txt", "b");
    let before = outside(&scratch);
    // The copy is open by the time `nested` is created in it.
    let files = acting_at(OperationStep::FolderCreated, 2, swap(&scratch, "pkg copy"));

    duplicate(&files, &scratch, "pkg").expect("copied where it was opened");

    assert_eq!(outside(&scratch), before);
    assert_eq!(scratch.read(".moved/nested/b.txt").as_deref(), Some("b"));
}

#[test]
fn a_duplicate_never_copies_in_the_target_of_a_swapped_original() {
    let scratch = Scratch::new();
    scratch.write("pkg/a.txt", "a");
    let files = acting_at(OperationStep::FolderCreated, 1, swap(&scratch, "pkg"));

    let result = duplicate(&files, &scratch, "pkg");

    assert!(result.is_err(), "{result:?}");
    assert!(!scratch.exists("pkg copy/secret.txt"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_duplicate_keeps_the_modes_of_files() {
    let scratch = Scratch::new();
    scratch.write("bin/run.sh", "echo\n");
    let original = scratch.root().join("bin/run.sh");
    fs::set_permissions(&original, fs::Permissions::from_mode(0o750)).expect("chmod");

    duplicate(&real().handlers, &scratch, "bin").expect("copied");

    let copy = fs::metadata(scratch.root().join("bin copy/run.sh")).expect("copy");
    assert_eq!(copy.permissions().mode() & 0o7777, 0o750);
}
