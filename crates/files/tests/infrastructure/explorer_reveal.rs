//! The Windows file manager (`explorer_system_revealer`: `explorer.exe /select,"<path>"`), with a
//! batch file in place of Explorer that records its command line as Windows hands it over
//! (`%*`, not split): Explorer never opens. Windows only (`main.rs`).

use std::fs;
use std::path::{Path, PathBuf};

use files::wiring::{FileHandlers, explorer_system_revealer};
use files::{FilesError, RevealInSystemCommand};
use test_support::{TIMEOUT, eventually_some};

use crate::support::{Scratch, WINDOWS, no_environment};

/// A batch file `explorer.bat` in `scratch` that writes its arguments, as given, to `asked` next
/// to it.
fn fake_explorer(scratch: &Scratch) -> PathBuf {
    let explorer = scratch.path().join("explorer.bat");
    let asked = scratch.path().join("asked");
    fs::write(
        &explorer,
        format!(
            "@echo off\r\n>\"{}.tmp\" echo(%*\r\nmove /y \"{0}.tmp\" \"{0}\" >nul\r\n",
            asked.display()
        ),
    )
    .expect("batch file");
    explorer
}

fn reveal_with(explorer: &Path, scratch: &Scratch, path: &str) -> Result<(), FilesError> {
    FileHandlers::with_revealer(
        explorer_system_revealer(explorer.to_path_buf()),
        WINDOWS,
        no_environment(),
    )
    .reveal_in_system
    .handle(RevealInSystemCommand {
        root: scratch.root_str(),
        path: path.to_owned(),
    })
}

/// The command line's arguments the fake recorded (it is not waited for).
fn asked(scratch: &Scratch) -> String {
    let asked = scratch.path().join("asked");
    let line =
        eventually_some(TIMEOUT, || fs::read_to_string(&asked).ok()).expect("explorer was run");
    fs::remove_file(&asked).expect("asked again later");
    line.trim_end_matches(['\r', '\n']).to_owned()
}

/// The path `asked` selects: `/select,"<path>"`, the path alone in quotes.
fn selected(asked: &str) -> PathBuf {
    assert!(
        asked.starts_with("/select,\"") && asked.ends_with('"'),
        "{asked}"
    );
    let path = asked
        .strip_prefix("/select,\"")
        .and_then(|rest| rest.strip_suffix('"'))
        .expect("`/select,` then the path alone in quotes");
    assert!(!path.contains('"'), "{asked}");
    assert!(!path.starts_with(r"\\?\"), "a verbatim path: {asked}");
    PathBuf::from(path)
}

fn same_file(a: &Path, b: &Path) -> bool {
    a.canonicalize().ok() == b.canonicalize().ok()
}

#[test]
fn revealing_asks_explorer_to_select_the_entry_with_the_path_alone_in_quotes() {
    let scratch = Scratch::new();
    scratch.write("docs/a file, with commas.txt", "a");
    let explorer = fake_explorer(&scratch);

    reveal_with(&explorer, &scratch, "docs/a file, with commas.txt").expect("revealed");
    let path = selected(&asked(&scratch));
    assert!(path.is_absolute(), "{}", path.display());
    assert!(
        same_file(
            &path,
            &scratch.root().join("docs").join("a file, with commas.txt")
        ),
        "{}",
        path.display()
    );

    // The root itself is shown too.
    reveal_with(&explorer, &scratch, "").expect("root revealed");
    let path = selected(&asked(&scratch));
    assert!(same_file(&path, &scratch.root()), "{}", path.display());
}

#[test]
fn an_explorer_that_cannot_run_is_a_reveal_error() {
    let scratch = Scratch::new();
    scratch.write("a.txt", "a");

    let refused = reveal_with(&scratch.path().join("no-explorer.exe"), &scratch, "a.txt");

    assert!(
        matches!(refused, Err(FilesError::Reveal { .. })),
        "{refused:?}"
    );
}

#[test]
fn nothing_outside_the_root_is_revealed() {
    let scratch = Scratch::new();
    let explorer = fake_explorer(&scratch);

    let refused = reveal_with(&explorer, &scratch, "../outside/secret.txt");

    assert!(
        matches!(refused, Err(FilesError::OutsideRoot(_))),
        "{refused:?}"
    );
    assert!(!scratch.path().join("asked").exists());
}
