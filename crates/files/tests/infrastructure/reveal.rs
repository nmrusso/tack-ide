//! The macOS file manager (`finder_system_revealer`: `open -R <path>`), with a script in place of
//! `open` that records what it is asked: Finder never opens, so it runs on every platform.

use std::fs;
use std::path::{Path, PathBuf};
use test_support::unix::PermissionsExt;

use files::wiring::{FileHandlers, finder_system_revealer};
use files::{FilesError, RevealInSystemCommand};

use crate::support::{Scratch, WINDOWS, no_environment};

/// A script `open` in `scratch` that writes its arguments, one a line, to `asked` next to it,
/// then runs `then` (its exit).
fn fake_open(scratch: &Scratch, then: &str) -> PathBuf {
    let open = scratch.path().join("open");
    let asked = scratch.path().join("asked");
    fs::write(
        &open,
        format!(
            "#!/bin/sh\nfor arg in \"$@\"; do printf '%s\\n' \"$arg\"; done > '{}'\n{then}\n",
            asked.display()
        ),
    )
    .expect("script");
    fs::set_permissions(&open, fs::Permissions::from_mode(0o755)).expect("chmod");
    open
}

fn reveal_with(open: &Path, scratch: &Scratch, path: &str) -> Result<(), FilesError> {
    FileHandlers::with_revealer(
        finder_system_revealer(open.to_path_buf()),
        WINDOWS,
        no_environment(),
    )
    .reveal_in_system
    .handle(RevealInSystemCommand {
        root: scratch.root_str(),
        path: path.to_owned(),
    })
}

fn asked(scratch: &Scratch) -> Vec<String> {
    fs::read_to_string(scratch.path().join("asked"))
        .expect("open was run")
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn revealing_asks_open_to_select_the_entry_in_finder() {
    let scratch = Scratch::new();
    scratch.write("docs/a file.txt", "a");
    let open = fake_open(&scratch, "exit 0");

    reveal_with(&open, &scratch, "docs/a file.txt").expect("revealed");
    assert_eq!(asked(&scratch), ["-R", &scratch.at("docs/a file.txt")]);

    // The root itself is shown too.
    reveal_with(&open, &scratch, "").expect("root revealed");
    assert_eq!(asked(&scratch), ["-R", &scratch.root_str()]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn what_open_says_when_it_refuses_is_the_reason() {
    let scratch = Scratch::new();
    scratch.write("a.txt", "a");
    let open = fake_open(&scratch, "echo 'LSOpenURLsWithRole() failed' >&2; exit 1");

    let refused = reveal_with(&open, &scratch, "a.txt");

    let Err(FilesError::Reveal { path, reason }) = refused else {
        panic!("not refused: {refused:?}");
    };
    assert_eq!(path, scratch.at("a.txt"));
    assert_eq!(reason, "LSOpenURLsWithRole() failed");
}

#[test]
fn an_open_that_cannot_run_is_a_reveal_error() {
    let scratch = Scratch::new();
    scratch.write("a.txt", "a");

    let refused = reveal_with(&scratch.path().join("no-open"), &scratch, "a.txt");

    assert!(
        matches!(refused, Err(FilesError::Reveal { .. })),
        "{refused:?}"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn nothing_outside_the_root_is_revealed() {
    let scratch = Scratch::new();
    let open = fake_open(&scratch, "exit 0");

    let refused = reveal_with(&open, &scratch, "../outside/secret.txt");

    assert!(
        matches!(refused, Err(FilesError::OutsideRoot(_))),
        "{refused:?}"
    );
    assert!(!scratch.path().join("asked").exists());
}
