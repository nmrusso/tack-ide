//! Delete goes to the freedesktop trash. The real `trash` crate runs in a child process whose
//! `XDG_DATA_HOME` (where the home trash lives) is inside the test's temporary directory, so the
//! user's trash is never touched. `std::env::set_var` is not an option (`unsafe_code` is
//! forbidden), hence the child process.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use files::wiring::{FileHandlers, OperationStep};
use files::{DeleteEntryCommand, FilesError};

use crate::support::{RecordingRevealer, Scratch, WINDOWS, no_environment, real};

/// Set only for the child: the temporary directory it works in.
const CHILD_SCRATCH: &str = "TACK_FILES_TRASH_TEST_SCRATCH";

fn trashed_names(trash: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(trash.join("files"))
        .expect("trash files")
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

/// Runs the ignored test `name` in a child process working in `scratch`; returns its trash.
fn run_isolated(name: &str, scratch: &Scratch) -> PathBuf {
    let data_home = scratch.path().join("data");
    fs::create_dir_all(&data_home).expect("data home");
    let child = Command::new(std::env::current_exe().expect("test binary"))
        .args([
            &format!("trash::{name}"),
            "--exact",
            "--ignored",
            "--test-threads=1",
        ])
        .env(CHILD_SCRATCH, scratch.path())
        .env("XDG_DATA_HOME", &data_home)
        .env("HOME", scratch.path().join("home"))
        .output()
        .expect("child test");
    assert!(
        child.status.success(),
        "the child test failed:\n{}{}",
        String::from_utf8_lossy(&child.stdout),
        String::from_utf8_lossy(&child.stderr)
    );
    let ran = String::from_utf8_lossy(&child.stdout);
    assert!(
        ran.contains("1 passed"),
        "the child test did not run:\n{ran}"
    );

    data_home.join("Trash")
}

/// The temporary directory of `run_isolated`, in its child only: never run against a real trash.
fn isolated_scratch() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os(CHILD_SCRATCH)?);
    let data_home = std::env::var_os("XDG_DATA_HOME").expect("isolated XDG_DATA_HOME");
    assert!(
        Path::new(&data_home).starts_with(&dir),
        "trash outside the scratch dir"
    );
    Some(dir)
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "the freedesktop trash, Linux only; the macOS one is the real user trash"
)]
#[test]
fn deleting_moves_files_folders_and_links_to_the_trash() {
    let scratch = Scratch::new();
    scratch.write("a.txt", "a");
    scratch.write("old/nested/b.txt", "b");
    symlink(scratch.outside(), scratch.root().join("escape")).expect("link");

    let trash = run_isolated("trash_child", &scratch);

    assert!(!scratch.exists("a.txt") && !scratch.exists("old") && !scratch.exists("escape"));
    assert_eq!(trashed_names(&trash), ["a.txt", "escape", "old"]);
    assert_eq!(
        fs::read_to_string(trash.join("files/old/nested/b.txt"))
            .ok()
            .as_deref(),
        Some("b")
    );
    assert!(
        fs::symlink_metadata(trash.join("files/escape"))
            .expect("trashed link")
            .file_type()
            .is_symlink()
    );
    assert!(trash.join("info/a.txt.trashinfo").is_file());
    // The link was trashed, never what it points to.
    assert!(scratch.secret_is_intact());
}

#[test]
#[ignore = "run by `deleting_moves_files_folders_and_links_to_the_trash` in a child process with an isolated trash"]
fn trash_child() {
    let Some(dir) = isolated_scratch() else {
        return;
    };
    let root = dir.join("root").display().to_string();
    let files = real().handlers;
    let delete = |path: &str| {
        files.delete_entry.handle(DeleteEntryCommand {
            root: root.clone(),
            path: path.to_owned(),
        })
    };

    delete("a.txt").expect("file trashed");
    delete("old").expect("folder trashed");
    delete("escape").expect("link trashed");
    assert!(matches!(delete(""), Err(FilesError::RootNotModifiable(_))));
    assert!(matches!(
        delete("../outside/secret.txt"),
        Err(FilesError::OutsideRoot(_))
    ));
}

/// `docs` and `notes`, each with a file that also exists outside the root.
fn with_namesakes() -> Scratch {
    let scratch = Scratch::new();
    scratch.write("docs/secret.txt", "docs");
    scratch.write("notes/secret.txt", "notes");
    scratch
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "the freedesktop trash, Linux only; the macOS one is the real user trash"
)]
#[test]
fn deleting_never_follows_a_folder_swapped_for_a_link() {
    let scratch = with_namesakes();

    let trash = run_isolated("swapped_trash_child", &scratch);

    assert!(scratch.secret_is_intact());
    // Swapped before its folder was opened: nothing is trashed. After: the file that was chosen.
    assert!(scratch.exists("docs-moved/secret.txt"));
    assert!(!scratch.exists("notes-moved/secret.txt"));
    assert_eq!(trashed_names(&trash), ["secret.txt"]);
    assert_eq!(
        fs::read_to_string(trash.join("files/secret.txt"))
            .ok()
            .as_deref(),
        Some("notes")
    );
}

#[test]
#[ignore = "run by `deleting_never_follows_a_folder_swapped_for_a_link` in a child process with an isolated trash"]
fn swapped_trash_child() {
    let Some(dir) = isolated_scratch() else {
        return;
    };
    let delete = |folder: &'static str, step: OperationStep| {
        let root = dir.join("root");
        let (swapped, aside) = (root.join(folder), root.join(format!("{folder}-moved")));
        let outside = dir.join("outside");
        FileHandlers::with_step_hook(
            Arc::new(RecordingRevealer::default()),
            WINDOWS,
            no_environment(),
            move |reached| {
                if reached == step {
                    fs::rename(&swapped, &aside).expect("moved aside");
                    symlink(&outside, &swapped).expect("swapped");
                }
            },
        )
        .delete_entry
        .handle(DeleteEntryCommand {
            root: root.display().to_string(),
            path: format!("{folder}/secret.txt"),
        })
    };

    delete("docs", OperationStep::PathChecked).expect_err("its folder is another one");
    delete("notes", OperationStep::FolderOpened).expect("trashed from where it is");
}
