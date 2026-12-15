use std::fs;

use changes::{ReadFileLineChangesQuery, ReadWorktreeFileStatusQuery};
use serde_json::{Value, json};

use crate::support::{Repo, handlers};

fn status(directory: &str) -> Value {
    let view = handlers()
        .read_worktree_file_status
        .handle(ReadWorktreeFileStatusQuery {
            root: directory.to_owned(),
        })
        .expect("status read");
    serde_json::to_value(view).expect("serializable")
}

fn hunks(directory: &str, path: &str) -> Value {
    let hunks = handlers()
        .read_file_line_changes
        .handle(ReadFileLineChangesQuery {
            root: directory.to_owned(),
            path: path.to_owned(),
        })
        .expect("line changes read");
    serde_json::to_value(hunks).expect("serializable")
}

fn entry(path: &str, status: &str, staged: bool) -> Value {
    json!({ "path": path, "status": status, "staged": staged })
}

#[test]
fn every_file_that_is_not_clean_with_its_status() {
    let repo = Repo::with_initial_commit();
    repo.write("old name.txt", "a\nb\nc\nd\ne\n");
    repo.write("doomed.txt", "x\n");
    repo.write(".gitignore", "*.log\n");
    repo.commit_all("more files");
    repo.write("src/lib.rs", "pub fn one() {}\npub fn two() {}\n");
    repo.write("README.md", "# app, staged\n");
    repo.git(&["add", "README.md"]);
    fs::remove_file(repo.root.join("doomed.txt")).expect("delete");
    repo.git(&["mv", "old name.txt", "new name.txt"]);
    repo.write("staged.txt", "s\n");
    repo.git(&["add", "staged.txt"]);
    repo.write("notes/deep/todo.md", "one\n");
    repo.write("debug.log", "ignored\n");

    let view = status(&repo.root.join("src").display().to_string());

    assert_eq!(view["root"], repo.dir());
    assert_eq!(view["truncated"], false);
    assert_eq!(
        view["entries"],
        json!([
            entry("README.md", "modified", true),
            entry("doomed.txt", "deleted", false),
            entry("new name.txt", "renamed", true),
            entry("notes/deep/todo.md", "untracked", false),
            entry("src/lib.rs", "modified", false),
            entry("staged.txt", "added", true),
        ])
    );
}

#[test]
fn a_merge_conflict_is_conflicted() {
    let repo = Repo::with_initial_commit();
    repo.git(&["checkout", "-q", "-b", "other"]);
    repo.write("README.md", "# theirs\n");
    repo.commit_all("theirs");
    repo.git(&["checkout", "-q", "main"]);
    repo.write("README.md", "# ours\n");
    repo.commit_all("ours");
    let merge = test_support::isolated_git(&repo.root)
        .args(["merge", "-q", "other"])
        .output()
        .expect("git runs");
    assert!(!merge.status.success(), "the merge conflicts");

    let view = status(&repo.dir());

    assert_eq!(
        view["entries"],
        json!([entry("README.md", "conflicted", false)])
    );
}

#[test]
fn a_clean_worktree_has_no_entries() {
    let repo = Repo::with_initial_commit();

    let view = status(&repo.dir());

    assert_eq!(view["entries"], json!([]));
}

#[test]
fn line_changes_of_a_modified_file() {
    let repo = Repo::empty();
    repo.write("list.txt", "a\nb\nc\nd\ne\n");
    repo.commit_all("list");
    // b modified, a line added after c, e removed at the end.
    repo.write("list.txt", "a\nB\nc\nnew\nd\n");

    assert_eq!(
        hunks(&repo.dir(), "list.txt"),
        json!([
            { "kind": "modified", "startLine": 2, "endLine": 2 },
            { "kind": "added", "startLine": 4, "endLine": 4 },
            { "kind": "deleted", "startLine": 5, "endLine": 5 },
        ])
    );
}

#[test]
fn line_changes_count_what_is_staged_too_and_lines_removed_at_the_top() {
    let repo = Repo::empty();
    repo.write("list.txt", "a\nb\nc\n");
    repo.commit_all("list");
    repo.write("list.txt", "b\nc\n");
    repo.git(&["add", "list.txt"]);

    assert_eq!(
        hunks(&repo.dir(), "list.txt"),
        json!([{ "kind": "deleted", "startLine": 1, "endLine": 1 }])
    );
}

#[test]
fn an_untracked_file_is_all_added() {
    let repo = Repo::with_initial_commit();
    repo.write("notes/todo.md", "one\ntwo\nthree");

    assert_eq!(
        hunks(
            &repo.root.join("notes").display().to_string(),
            "notes/todo.md"
        ),
        json!([{ "kind": "added", "startLine": 1, "endLine": 3 }])
    );
}

#[test]
fn before_the_first_commit_a_staged_file_is_all_added() {
    let repo = Repo::empty();
    repo.write("first.txt", "x\ny\n");
    repo.git(&["add", "first.txt"]);

    assert_eq!(
        hunks(&repo.dir(), "first.txt"),
        json!([{ "kind": "added", "startLine": 1, "endLine": 2 }])
    );
}

#[test]
fn clean_ignored_binary_and_missing_files_have_no_line_changes() {
    let repo = Repo::with_initial_commit();
    repo.write(".gitignore", "*.log\n");
    fs::write(repo.root.join("logo.bin"), [0_u8, 1, 2, 0, 3]).expect("binary");
    repo.commit_all("more");
    fs::write(repo.root.join("logo.bin"), [0_u8, 9, 9, 0, 3]).expect("binary changed");
    repo.write("debug.log", "ignored\n");

    for path in ["README.md", "debug.log", "logo.bin", "nowhere.txt"] {
        assert_eq!(hunks(&repo.dir(), path), json!([]), "{path}");
    }
}
