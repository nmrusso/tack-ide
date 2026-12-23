//! The capped reads and the visible entries of the `FileSystem` contract, on the real disk.

use std::fs::File;
use std::path::Path;
use std::sync::Arc;
use test_support::unix::symlink;

use files::{EntryKind, FileSystem, FilesError};
use shared::FixedProcessEnvironment;

use crate::support::Scratch;

/// Reads anywhere in the scratch's file system: every path there is inside its top folder (`/`,
/// or on Windows the drive's root, `C:\`; a bare `/` there is the current drive's, maybe another).
fn anywhere(scratch: &Scratch) -> &Path {
    scratch.path().ancestors().last().expect("a top folder")
}

fn file_system() -> Arc<dyn FileSystem> {
    files::wiring::file_system_with(Arc::new(FixedProcessEnvironment::new(Vec::new())))
}

#[test]
fn a_file_up_to_the_cap_is_read_whole() {
    let scratch = Scratch::new();
    scratch.write("notes.md", "0123456789");
    let files = file_system();

    let read = files
        .read_text_capped(&scratch.root(), Path::new("notes.md"), 10)
        .expect("read");

    assert_eq!(read, b"0123456789");
}

#[test]
fn a_file_over_the_cap_is_refused_with_its_size() {
    let scratch = Scratch::new();
    scratch.write("notes.md", "0123456789A");
    let files = file_system();

    let refused = files.read_text_capped(&scratch.root(), Path::new("notes.md"), 10);

    assert!(
        matches!(
            refused,
            Err(FilesError::TooLarge {
                size: 11,
                limit: 10,
                ..
            })
        ),
        "{refused:?}"
    );
}

#[test]
fn a_huge_file_is_refused_without_being_read_whole() {
    let scratch = Scratch::new();
    let huge = scratch.root().join("huge.log");
    // Sparse: no disk space, but reading it whole would allocate 4 GiB.
    File::create(&huge)
        .and_then(|file| file.set_len(4 << 30))
        .expect("sparse file");
    let files = file_system();

    let refused = files.read_text_capped(&scratch.root(), Path::new("huge.log"), 1024);

    assert!(
        matches!(
            refused,
            Err(FilesError::TooLarge {
                size: 4_294_967_296,
                limit: 1024,
                ..
            })
        ),
        "{refused:?}"
    );
}

#[test]
fn a_path_resolving_outside_the_root_is_refused_and_any_root_contains_it() {
    let scratch = Scratch::new();
    symlink(
        scratch.outside().join("secret.txt"),
        scratch.root().join("link.txt"),
    )
    .expect("symlink");
    let files = file_system();

    for path in ["link.txt", "../outside/secret.txt"] {
        let refused = files.read_text_capped(&scratch.root(), Path::new(path), 1024);
        assert!(
            matches!(refused, Err(FilesError::OutsideRoot(_))),
            "{path}: {refused:?}"
        );
    }
    let anywhere = files
        .read_text_capped(anywhere(&scratch), &scratch.root().join("link.txt"), 1024)
        .expect("read through the link");
    assert_eq!(anywhere, b"secret");
}

#[test]
fn a_missing_file_or_a_folder_is_not_read() {
    let scratch = Scratch::new();
    scratch.write("src/lib.rs", "");
    let files = file_system();

    let missing = files.read_text_capped(&scratch.root(), Path::new("missing.md"), 1024);
    let folder = files.read_text_capped(&scratch.root(), Path::new("src"), 1024);
    let no_root = files.read_text_capped(&scratch.path().join("gone"), Path::new("a.md"), 1024);

    assert!(
        matches!(missing, Err(FilesError::NotFound(_))),
        "{missing:?}"
    );
    assert!(matches!(folder, Err(FilesError::NotAFile(_))), "{folder:?}");
    assert!(
        matches!(no_root, Err(FilesError::NotFound(_))),
        "{no_root:?}"
    );
}

#[test]
fn a_whole_read_stops_a_byte_past_its_cap() {
    let scratch = Scratch::new();
    scratch.write("grown.log", "0123456789");
    let path = scratch.root().join("grown.log");
    let read = |max| file_system().read(&path, max).expect("read").bytes;

    assert_eq!(read(4), b"01234", "enough to know that it is larger");
    assert_eq!(read(10), b"0123456789");
}

#[test]
fn the_head_of_a_file_is_at_most_the_cap() {
    let scratch = Scratch::new();
    scratch.write("long.md", "0123456789");
    scratch.write("short.md", "012");
    let files = file_system();

    let long = files
        .read_head(&scratch.root(), Path::new("long.md"), 4)
        .expect("head");
    let short = files
        .read_head(&scratch.root(), Path::new("short.md"), 4)
        .expect("whole");

    assert_eq!(long, b"0123");
    assert_eq!(short, b"012");
}

#[test]
fn the_head_stays_inside_the_root() {
    let scratch = Scratch::new();
    let files = file_system();

    let refused = files.read_head(&scratch.root(), Path::new("../outside/secret.txt"), 4);

    assert!(
        matches!(refused, Err(FilesError::OutsideRoot(_))),
        "{refused:?}"
    );
}

#[test]
fn visible_entries_are_sorted_by_name_without_hidden_ones() {
    let scratch = Scratch::new();
    scratch.write("b.md", "");
    scratch.write("a/x.md", "");
    scratch.write(".hidden/x.md", "");
    scratch.write(".env", "");
    scratch.write("C.md", "");
    symlink(scratch.root().join("a"), scratch.root().join("linked")).expect("symlink");
    let files = file_system();

    let entries = files.visible_entries(&scratch.root()).expect("listed");

    let seen: Vec<(&str, EntryKind, bool)> = entries
        .iter()
        .map(|entry| (entry.name.as_str(), entry.kind, entry.symlink))
        .collect();
    assert_eq!(
        seen,
        [
            ("C.md", EntryKind::File, false),
            ("a", EntryKind::Directory, false),
            ("b.md", EntryKind::File, false),
            ("linked", EntryKind::Directory, true),
        ]
    );
    assert_eq!(entries[1].path, scratch.root().join("a"));
}

#[test]
fn visible_entries_of_a_missing_folder_are_not_found() {
    let scratch = Scratch::new();
    let files = file_system();

    let missing = files.visible_entries(&scratch.root().join("missing"));

    assert!(
        matches!(missing, Err(FilesError::NotFound(_))),
        "{missing:?}"
    );
}
