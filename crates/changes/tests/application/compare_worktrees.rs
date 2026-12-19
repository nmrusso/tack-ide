use changes::{ChangeStatus, ChangesError, CompareWorktreesQuery};
use test_support::abs;

use crate::fakes::{change, feature_root, fixture, main_root};

fn compare(left: &str, right: &str) -> CompareWorktreesQuery {
    CompareWorktreesQuery {
        left: left.to_owned(),
        right: right.to_owned(),
    }
}

#[test]
fn compares_committed_heads_and_uncommitted_files_on_disk() {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("m1"));
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));
    fixture.git.committed(
        "m1",
        "h1",
        vec![change(ChangeStatus::Added, "src/feature.rs", 10, 0)],
    );
    // Dirty on the right only: differs on disk.
    fixture.git.uncommitted(
        feature_root(),
        vec![change(ChangeStatus::Modified, "a.rs", 1, 1)],
    );
    fixture.git.on_disk(main_root(), "a.rs", "one\n");
    fixture.git.on_disk(feature_root(), "a.rs", "two\n");
    // Dirty on the left, same content on both sides: left out.
    fixture.git.uncommitted(
        main_root(),
        vec![change(ChangeStatus::Modified, "same.rs", 1, 1)],
    );
    fixture.git.on_disk(main_root(), "same.rs", "x\n");
    fixture.git.on_disk(feature_root(), "same.rs", "x\n");

    let view = fixture
        .handlers
        .compare_worktrees
        .handle(compare(main_root(), feature_root()))
        .expect("compared");

    assert_eq!(view.left.root, main_root());
    assert_eq!(view.right.branch.as_deref(), Some("feature"));
    assert_eq!(view.committed.len(), 1);
    assert_eq!(view.committed[0].path, "src/feature.rs");
    assert_eq!(view.uncommitted.len(), 1);
    assert_eq!(view.uncommitted[0].path, "a.rs");
    let json = serde_json::to_value(&view).expect("serializable");
    assert_eq!(json["uncommitted"][0]["status"], "modified");
}

#[test]
fn a_file_only_on_one_side_is_added_or_deleted() {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("m1"));
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));
    fixture.git.uncommitted(
        feature_root(),
        vec![change(ChangeStatus::Added, "new.rs", 2, 0)],
    );
    fixture.git.on_disk(feature_root(), "new.rs", "a\nb\n");
    fixture.git.uncommitted(
        main_root(),
        vec![change(ChangeStatus::Added, "draft.md", 1, 0)],
    );
    fixture.git.on_disk(main_root(), "draft.md", "x\n");

    let view = fixture
        .handlers
        .compare_worktrees
        .handle(compare(main_root(), feature_root()))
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
fn worktrees_of_different_repositories_cannot_be_compared() {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("m1"));
    let elsewhere = abs("/elsewhere/repo");
    fixture
        .git
        .locate_at(&elsewhere, &elsewhere, &abs("/elsewhere/repo/.git"));

    let error = fixture
        .handlers
        .compare_worktrees
        .handle(compare(main_root(), &elsewhere))
        .expect_err("other repo");

    assert_eq!(error, ChangesError::WorktreeNotFound(elsewhere));
}
