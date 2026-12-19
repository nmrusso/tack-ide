use changes::{ChangesError, LineHunk, ReadFileLineChangesQuery};
use serde_json::json;

use crate::fakes::{FEATURE, REPO, fixture};

fn read(root: &str, path: &str) -> ReadFileLineChangesQuery {
    ReadFileLineChangesQuery {
        root: root.to_owned(),
        path: path.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn gives_the_hunks_of_a_file_vs_head() {
    let fixture = fixture();
    fixture
        .git
        .locate_at(&format!("{FEATURE}/src"), FEATURE, REPO);
    fixture.git.hunks(
        FEATURE,
        "src/lib.rs",
        [
            LineHunk::from_ranges(0, 2, 3),
            LineHunk::from_ranges(1, 8, 1),
            LineHunk::from_ranges(4, 12, 0),
        ]
        .into_iter()
        .flatten()
        .collect(),
    );

    let hunks = fixture
        .handlers
        .read_file_line_changes
        .handle(read(&format!("{FEATURE}/src"), "src/lib.rs"))
        .expect("read");

    assert_eq!(
        serde_json::to_value(&hunks).expect("json"),
        json!([
            { "kind": "added", "startLine": 2, "endLine": 4 },
            { "kind": "modified", "startLine": 8, "endLine": 8 },
            { "kind": "deleted", "startLine": 12, "endLine": 12 },
        ])
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_clean_file_has_no_hunks() {
    let fixture = fixture();
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));

    let hunks = fixture
        .handlers
        .read_file_line_changes
        .handle(read(FEATURE, "README.md"))
        .expect("read");

    assert!(hunks.is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_path_leaving_the_worktree_is_refused() {
    let fixture = fixture();
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));

    let climbing = fixture
        .handlers
        .read_file_line_changes
        .handle(read(FEATURE, "../secrets.txt"));
    let absolute = fixture
        .handlers
        .read_file_line_changes
        .handle(read(FEATURE, "/etc/passwd"));

    assert!(matches!(climbing, Err(ChangesError::InvalidPath { .. })));
    assert!(matches!(absolute, Err(ChangesError::InvalidPath { .. })));
}
