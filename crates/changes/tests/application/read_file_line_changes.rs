use changes::{ChangesError, LineHunk, ReadFileLineChangesQuery};
use serde_json::json;

use crate::fakes::{REPO, feature_root, fixture};
use test_support::abs;

fn read(root: &str, path: &str) -> ReadFileLineChangesQuery {
    ReadFileLineChangesQuery {
        root: root.to_owned(),
        path: path.to_owned(),
    }
}

#[test]
fn gives_the_hunks_of_a_file_vs_head() {
    let fixture = fixture();
    fixture
        .git
        .locate_at(&abs("/work/app-feature/src"), feature_root(), REPO);
    fixture.git.hunks(
        feature_root(),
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
        .handle(read(&abs("/work/app-feature/src"), "src/lib.rs"))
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
fn a_clean_file_has_no_hunks() {
    let fixture = fixture();
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));

    let hunks = fixture
        .handlers
        .read_file_line_changes
        .handle(read(feature_root(), "README.md"))
        .expect("read");

    assert!(hunks.is_empty());
}

#[test]
fn a_path_leaving_the_worktree_is_refused() {
    let fixture = fixture();
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));

    let climbing = fixture
        .handlers
        .read_file_line_changes
        .handle(read(feature_root(), "../secrets.txt"));
    let absolute = fixture
        .handlers
        .read_file_line_changes
        .handle(read(feature_root(), "/etc/passwd"));

    assert!(matches!(climbing, Err(ChangesError::InvalidPath { .. })));
    assert!(matches!(absolute, Err(ChangesError::InvalidPath { .. })));
}
