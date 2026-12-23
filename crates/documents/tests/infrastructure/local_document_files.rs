use std::fs;
use std::process::Command;
use std::sync::Arc;

use documents::wiring::local_document_files;
use documents::{DocumentError, DocumentFiles};
use test_support::unix::symlink;
use test_support::{ScratchDir, scratch_dir};

fn files() -> Arc<dyn DocumentFiles> {
    local_document_files(None)
}

/// A folder by its canonical path (macOS' temporary one is behind a link).
fn folder() -> ScratchDir {
    scratch_dir()
}

#[test]
fn a_file_is_resolved_through_its_links_and_nothing_else_is_one() {
    let scratch = folder();
    let real = scratch.write("real/a.png", "x");
    symlink(scratch.path().join("real"), scratch.path().join("alias")).expect("link");
    let real = files().resolve(&real).expect("resolved");

    assert_eq!(
        files().resolve(&scratch.path().join("alias/../alias/a.png")),
        Ok(real)
    );
    assert!(matches!(
        files().resolve(&scratch.path().join("real")),
        Err(DocumentError::NotAFile(_))
    ));
    assert!(matches!(
        files().resolve(&scratch.path().join("real/gone.png")),
        Err(DocumentError::NotFound(_))
    ));
    assert!(matches!(
        files().resolve(&scratch.path().join("real/a.png/b.png")),
        Err(DocumentError::NotFound(_))
    ));
}

#[test]
fn a_file_moved_behind_a_link_is_not_the_one_recorded() {
    let scratch = folder();
    let secret = scratch.write("secret.txt", "secret");
    let notes = files()
        .resolve(&scratch.write("docs/notes.txt", "x"))
        .expect("resolved");
    assert_eq!(files().ensure_unmoved(&notes), Ok(()));

    fs::remove_file(&notes).expect("removed");
    assert!(matches!(
        files().ensure_unmoved(&notes),
        Err(DocumentError::NotFound(_))
    ));

    symlink(&secret, &notes).expect("link");
    assert!(matches!(
        files().ensure_unmoved(&notes),
        Err(DocumentError::NotAFile(_))
    ));

    // One of its folders is a link now, the file itself a regular one.
    fs::remove_dir_all(scratch.path().join("docs")).expect("removed");
    scratch.write("other/notes.txt", "secret");
    symlink(scratch.path().join("other"), scratch.path().join("docs")).expect("link");
    assert!(matches!(
        files().ensure_unmoved(&notes),
        Err(DocumentError::NotAFile(_))
    ));
}

#[test]
#[cfg_attr(not(unix), ignore = "Unix only: a FIFO (`mkfifo`)")]
fn a_pipe_is_refused_without_waiting_for_its_writer() {
    let scratch = folder();
    let pipe = scratch.path().join("pipe.txt");
    let made = Command::new("mkfifo").arg(&pipe).status().expect("mkfifo");
    assert!(made.success());

    assert!(matches!(
        files().resolve(&pipe),
        Err(DocumentError::NotAFile(_))
    ));
    assert!(matches!(
        files().ensure_unmoved(&pipe),
        Err(DocumentError::NotAFile(_))
    ));
    assert!(matches!(
        files().head(&pipe, 16),
        Err(DocumentError::NotAFile(_))
    ));
}

#[test]
fn the_start_of_a_file_is_read() {
    let scratch = folder();
    let file = files()
        .resolve(&scratch.write("tool", "#!/bin/sh\n"))
        .expect("resolved");
    assert_eq!(files().head(&file, 2), Ok(b"#!".to_vec()));
}
