use std::fs;
use test_support::unix::symlink;

use changes::{ChangesError, ReadFileAtRevisionQuery};
use serde_json::{Value, json};
use test_support::scratch_dir;

use crate::support::{Repo, handlers};

fn read(repo: &Repo, path: &str, revision: Option<&str>) -> Result<Value, ChangesError> {
    handlers()
        .read_file_at_revision
        .handle(ReadFileAtRevisionQuery {
            directory: repo.dir(),
            path: path.to_owned(),
            revision: revision.map(str::to_owned),
        })
        .map(|view| serde_json::to_value(view).expect("serializable"))
}

#[test]
fn reads_both_sides_of_a_change() {
    let repo = Repo::with_initial_commit();
    let first = repo.git(&["rev-parse", "HEAD"]);
    repo.write("src/lib.rs", "pub fn one() {}\npub fn two() {}\n");
    repo.commit_all("two");
    repo.write("src/lib.rs", "// wip\n");

    assert_eq!(
        read(&repo, "src/lib.rs", Some(&first)).expect("read"),
        json!({ "kind": "text", "text": "pub fn one() {}\n" })
    );
    assert_eq!(
        read(&repo, "src/lib.rs", Some("HEAD")).expect("read"),
        json!({ "kind": "text", "text": "pub fn one() {}\npub fn two() {}\n" })
    );
    assert_eq!(
        read(&repo, "src/lib.rs", None).expect("read"),
        json!({ "kind": "text", "text": "// wip\n" })
    );
}

#[test]
fn a_file_absent_on_one_side_is_missing() {
    let repo = Repo::with_initial_commit();
    repo.write("new.rs", "n\n");

    assert_eq!(
        read(&repo, "new.rs", Some("HEAD")).expect("read"),
        json!({ "kind": "missing" })
    );
    assert_eq!(
        read(&repo, "gone.rs", None).expect("read"),
        json!({ "kind": "missing" })
    );
    // A folder is not a file.
    assert_eq!(
        read(&repo, "src", Some("HEAD")).expect("read"),
        json!({ "kind": "missing" })
    );
}

#[test]
fn binary_files_come_back_without_content() {
    let repo = Repo::with_initial_commit();
    fs::write(repo.root.join("logo.bin"), [0u8, 159, 146, 150]).expect("write");
    repo.commit_all("logo");

    assert_eq!(
        read(&repo, "logo.bin", Some("HEAD")).expect("read"),
        json!({ "kind": "binary", "size": 4 })
    );
    assert_eq!(
        read(&repo, "logo.bin", None).expect("read"),
        json!({ "kind": "binary", "size": 4 })
    );
}

#[test]
fn an_unknown_revision_is_not_found() {
    let repo = Repo::with_initial_commit();

    assert_eq!(
        read(&repo, "README.md", Some("no-such-branch")),
        Err(ChangesError::RevisionNotFound("no-such-branch".to_owned()))
    );
}

#[test]
fn a_symlink_out_of_the_worktree_is_refused() {
    let repo = Repo::with_initial_commit();
    let outside = scratch_dir();
    fs::write(outside.path().join("secret.txt"), "secret\n").expect("write");
    symlink(
        outside.path().join("secret.txt"),
        repo.root.join("link.txt"),
    )
    .expect("symlink");

    assert_eq!(
        read(&repo, "link.txt", None),
        Err(ChangesError::PathOutsideWorktree("link.txt".to_owned()))
    );
}
