use std::path::PathBuf;

use files::{DeleteEntryCommand, FilesError};

use crate::fakes::{ROOT, at, fixture};

fn delete(path: &str) -> DeleteEntryCommand {
    DeleteEntryCommand {
        root: ROOT.to_owned(),
        path: path.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_file_or_folder_goes_to_the_trash() {
    let fixture = fixture();
    fixture.fs.dir(&at("old"));
    fixture.fs.file(&at("old/a.txt"), "a");

    fixture
        .handlers
        .delete_entry
        .handle(delete("old"))
        .expect("trashed");

    assert!(!fixture.fs.exists(&at("old/a.txt")));
    assert_eq!(
        *fixture.fs.trashed.lock().expect("lock"),
        [PathBuf::from(at("old"))]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_symlink_is_trashed_itself_never_its_target() {
    let fixture = fixture();
    fixture.fs.link(&at("escape"), "/outside");

    fixture
        .handlers
        .delete_entry
        .handle(delete("escape"))
        .expect("trashed");

    assert_eq!(
        *fixture.fs.trashed.lock().expect("lock"),
        [PathBuf::from(at("escape"))]
    );
    assert!(fixture.fs.exists("/outside/secret.txt"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_root_itself_cannot_be_deleted() {
    let fixture = fixture();

    for root in ["", ROOT, ".", "sub/..", "/work/app/"] {
        if root == "sub/.." {
            fixture.fs.dir(&at("sub"));
        }
        let error = fixture
            .handlers
            .delete_entry
            .handle(delete(root))
            .expect_err("refused");
        assert!(
            matches!(error, FilesError::RootNotModifiable(_)),
            "{root:?}: {error:?}"
        );
    }
    assert!(fixture.fs.trashed.lock().expect("lock").is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_missing_entry_is_not_found() {
    let fixture = fixture();

    assert!(matches!(
        fixture.handlers.delete_entry.handle(delete("ghost.txt")),
        Err(FilesError::NotFound(_))
    ));
}
