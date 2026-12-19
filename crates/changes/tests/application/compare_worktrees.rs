use changes::{ChangeStatus, ChangesError, CompareWorktreesQuery};

use crate::fakes::{FEATURE, MAIN, change, fixture};

fn compare(left: &str, right: &str) -> CompareWorktreesQuery {
    CompareWorktreesQuery {
        left: left.to_owned(),
        right: right.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn compares_committed_heads_and_uncommitted_files_on_disk() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("m1"));
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    fixture.git.committed(
        "m1",
        "h1",
        vec![change(ChangeStatus::Added, "src/feature.rs", 10, 0)],
    );
    // Dirty on the right only: differs on disk.
    fixture
        .git
        .uncommitted(FEATURE, vec![change(ChangeStatus::Modified, "a.rs", 1, 1)]);
    fixture.git.on_disk(MAIN, "a.rs", "one\n");
    fixture.git.on_disk(FEATURE, "a.rs", "two\n");
    // Dirty on the left, same content on both sides: left out.
    fixture
        .git
        .uncommitted(MAIN, vec![change(ChangeStatus::Modified, "same.rs", 1, 1)]);
    fixture.git.on_disk(MAIN, "same.rs", "x\n");
    fixture.git.on_disk(FEATURE, "same.rs", "x\n");

    let view = fixture
        .handlers
        .compare_worktrees
        .handle(compare(MAIN, FEATURE))
        .expect("compared");

    assert_eq!(view.left.root, MAIN);
    assert_eq!(view.right.branch.as_deref(), Some("feature"));
    assert_eq!(view.committed.len(), 1);
    assert_eq!(view.committed[0].path, "src/feature.rs");
    assert_eq!(view.uncommitted.len(), 1);
    assert_eq!(view.uncommitted[0].path, "a.rs");
    let json = serde_json::to_value(&view).expect("serializable");
    assert_eq!(json["uncommitted"][0]["status"], "modified");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_file_only_on_one_side_is_added_or_deleted() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("m1"));
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    fixture
        .git
        .uncommitted(FEATURE, vec![change(ChangeStatus::Added, "new.rs", 2, 0)]);
    fixture.git.on_disk(FEATURE, "new.rs", "a\nb\n");
    fixture
        .git
        .uncommitted(MAIN, vec![change(ChangeStatus::Added, "draft.md", 1, 0)]);
    fixture.git.on_disk(MAIN, "draft.md", "x\n");

    let view = fixture
        .handlers
        .compare_worktrees
        .handle(compare(MAIN, FEATURE))
        .expect("compared");

    let json = serde_json::to_value(&view.uncommitted).expect("serializable");
    assert_eq!(json[0]["path"], "draft.md");
    assert_eq!(json[0]["status"], "deleted");
    assert_eq!(json[0]["deletions"], 1);
    assert_eq!(json[1]["path"], "new.rs");
    assert_eq!(json[1]["status"], "added");
    assert_eq!(json[1]["additions"], 2);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn worktrees_of_different_repositories_cannot_be_compared() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("m1"));
    fixture
        .git
        .locate_at("/elsewhere/repo", "/elsewhere/repo", "/elsewhere/repo/.git");

    let error = fixture
        .handlers
        .compare_worktrees
        .handle(compare(MAIN, "/elsewhere/repo"))
        .expect_err("other repo");

    assert_eq!(
        error,
        ChangesError::WorktreeNotFound("/elsewhere/repo".to_owned())
    );
}
