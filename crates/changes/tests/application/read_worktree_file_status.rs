use changes::{ChangesError, FileStatus, FileStatusEntry, ReadWorktreeFileStatusQuery};
use serde_json::{Value, json};

use crate::fakes::{FEATURE, MAIN, REPO, fixture, path};

fn read(root: &str) -> ReadWorktreeFileStatusQuery {
    ReadWorktreeFileStatusQuery {
        root: root.to_owned(),
    }
}

fn entry(p: &str, status: FileStatus, staged: bool) -> FileStatusEntry {
    FileStatusEntry::new(path(p), status, staged)
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_the_files_that_are_not_clean_relative_to_the_worktree_root() {
    let fixture = fixture();
    fixture
        .git
        .locate_at(&format!("{FEATURE}/src"), FEATURE, REPO);
    fixture.git.statuses(
        FEATURE,
        vec![
            entry("src/new.rs", FileStatus::Untracked, false),
            entry("README.md", FileStatus::Modified, true),
            entry("src/merge.rs", FileStatus::Conflicted, false),
            entry("old.rs", FileStatus::Deleted, false),
            entry("lib/moved.rs", FileStatus::Renamed, true),
            entry("added.rs", FileStatus::Added, true),
        ],
    );

    let view = fixture
        .handlers
        .read_worktree_file_status
        .handle(read(&format!("{FEATURE}/src")))
        .expect("read");

    assert_eq!(
        serde_json::to_value(&view).expect("json"),
        json!({
            "root": FEATURE,
            "entries": [
                { "path": "README.md", "status": "modified", "staged": true },
                { "path": "added.rs", "status": "added", "staged": true },
                { "path": "lib/moved.rs", "status": "renamed", "staged": true },
                { "path": "old.rs", "status": "deleted", "staged": false },
                { "path": "src/merge.rs", "status": "conflicted", "staged": false },
                { "path": "src/new.rs", "status": "untracked", "staged": false },
            ],
            "truncated": false,
        })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn never_lists_git_metadata() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("h0"));
    fixture.git.statuses(
        MAIN,
        vec![
            entry("vendor/dep/.git", FileStatus::Untracked, false),
            entry("a.rs", FileStatus::Modified, false),
        ],
    );

    let view = fixture
        .handlers
        .read_worktree_file_status
        .handle(read(MAIN))
        .expect("read");

    let json = serde_json::to_value(&view).expect("json");
    assert_eq!(json["entries"].as_array().expect("entries").len(), 1);
    assert_eq!(json["entries"][0]["path"], "a.rs");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn past_five_thousand_entries_the_status_is_truncated() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("h0"));
    fixture.git.statuses(
        MAIN,
        (0..5001)
            .map(|n| entry(&format!("gen/{n:05}.txt"), FileStatus::Untracked, false))
            .collect(),
    );

    let view = fixture
        .handlers
        .read_worktree_file_status
        .handle(read(MAIN))
        .expect("read");

    let json = serde_json::to_value(&view).expect("json");
    assert_eq!(json["truncated"], Value::Bool(true));
    assert_eq!(json["entries"].as_array().expect("entries").len(), 5000);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_outside_git_or_relative_is_refused() {
    let fixture = fixture();

    let outside = fixture
        .handlers
        .read_worktree_file_status
        .handle(read("/tmp/plain"));
    let relative = fixture
        .handlers
        .read_worktree_file_status
        .handle(read("work/app"));

    assert!(matches!(outside, Err(ChangesError::NotAGitRepository(_))));
    assert!(matches!(relative, Err(ChangesError::RelativePath(_))));
}
