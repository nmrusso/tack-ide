use changes::{ChangeStatus, ChangesError, FileChange, LineCounts, ListChangesQuery};

use crate::fakes::{change, feature_root, fixture, main_root, path};
use test_support::abs;

fn query(directory: &str) -> ListChangesQuery {
    ListChangesQuery {
        directory: directory.to_owned(),
    }
}

/// `feature_root()` on branch `feature` at `h1`, forked from `main` (`m1`) at `mb`.
fn feature_fixture() -> crate::fakes::Fixture {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("m1"));
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));
    fixture.git.commit(feature_root(), "main", "m1");
    fixture.git.merge_base("h1", "m1", "mb");
    fixture
}

#[test]
fn lists_uncommitted_and_on_branch_changes_with_status_and_counts() {
    let fixture = feature_fixture();
    fixture.git.locate_at(
        &abs("/work/app-feature/src"),
        feature_root(),
        crate::fakes::REPO,
    );
    fixture.git.uncommitted(
        feature_root(),
        vec![
            change(ChangeStatus::Modified, "src/lib.rs", 3, 1),
            change(ChangeStatus::Added, "notes.txt", 2, 0),
        ],
    );
    fixture.git.committed(
        "mb",
        "h1",
        vec![
            FileChange::new(
                ChangeStatus::Renamed,
                path("src/new.rs"),
                Some(path("src/old.rs")),
                Some(LineCounts::new(1, 0)),
            ),
            FileChange::new(ChangeStatus::Modified, path("logo.png"), None, None),
            change(ChangeStatus::Deleted, "gone.rs", 0, 7),
        ],
    );

    let view = fixture
        .handlers
        .list_changes
        .handle(query(&abs("/work/app-feature/src")))
        .expect("listed");

    assert_eq!(view.root, feature_root());
    assert_eq!(view.branch.as_deref(), Some("feature"));
    assert_eq!(view.head.as_deref(), Some("h1"));
    assert_eq!(view.base, "main");
    assert_eq!(view.merge_base.as_deref(), Some("mb"));
    let json = serde_json::to_value(&view).expect("serializable");
    assert_eq!(json["uncommitted"][0]["path"], "src/lib.rs");
    assert_eq!(json["uncommitted"][0]["status"], "modified");
    assert_eq!(json["uncommitted"][0]["additions"], 3);
    assert_eq!(json["uncommitted"][0]["deletions"], 1);
    assert_eq!(json["uncommitted"][1]["status"], "added");
    assert_eq!(json["onBranch"][0]["status"], "renamed");
    assert_eq!(json["onBranch"][0]["path"], "src/new.rs");
    assert_eq!(json["onBranch"][0]["previousPath"], "src/old.rs");
    assert_eq!(json["onBranch"][1]["additions"], serde_json::Value::Null);
    assert_eq!(json["onBranch"][2]["status"], "deleted");
    assert_eq!(json["mergeBase"], "mb");
}

#[test]
fn without_the_base_branch_the_branch_group_is_empty() {
    let fixture = fixture();
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));
    fixture.git.uncommitted(
        feature_root(),
        vec![change(ChangeStatus::Modified, "a.rs", 1, 1)],
    );

    let view = fixture
        .handlers
        .list_changes
        .handle(query(feature_root()))
        .expect("listed");

    assert_eq!(view.base, "main");
    assert_eq!(view.merge_base, None);
    assert!(view.on_branch.is_empty());
    assert_eq!(view.uncommitted.len(), 1);
}

#[test]
fn the_base_is_found_on_origin_when_there_is_no_local_branch() {
    let fixture = fixture();
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));
    fixture.git.commit(feature_root(), "origin/main", "o1");
    fixture.git.merge_base("h1", "o1", "mb");
    fixture
        .git
        .committed("mb", "h1", vec![change(ChangeStatus::Added, "x.rs", 1, 0)]);

    let view = fixture
        .handlers
        .list_changes
        .handle(query(feature_root()))
        .expect("listed");

    assert_eq!(view.merge_base.as_deref(), Some("mb"));
    assert_eq!(view.on_branch.len(), 1);
}

#[test]
fn before_the_first_commit_only_uncommitted_changes_are_listed() {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), None);
    fixture.git.uncommitted(
        main_root(),
        vec![change(ChangeStatus::Added, "README.md", 1, 0)],
    );

    let view = fixture
        .handlers
        .list_changes
        .handle(query(main_root()))
        .expect("listed");

    assert_eq!(view.head, None);
    assert_eq!(view.merge_base, None);
    assert!(view.on_branch.is_empty());
    assert_eq!(view.uncommitted.len(), 1);
}

#[test]
fn a_detached_head_has_no_branch() {
    let fixture = fixture();
    fixture.git.worktree(feature_root(), None, Some("h1"));

    let view = fixture
        .handlers
        .list_changes
        .handle(query(feature_root()))
        .expect("listed");

    assert_eq!(view.branch, None);
}

#[test]
fn a_folder_outside_git_has_nothing_to_compare() {
    let fixture = fixture();

    let error = fixture
        .handlers
        .list_changes
        .handle(query(&abs("/tmp/not-a-repo")))
        .expect_err("not a repo");

    assert_eq!(
        error,
        ChangesError::NotAGitRepository(abs("/tmp/not-a-repo"))
    );
}

#[test]
fn a_relative_directory_is_rejected() {
    let fixture = fixture();

    let error = fixture
        .handlers
        .list_changes
        .handle(query("work/app"))
        .expect_err("relative");

    assert_eq!(error, ChangesError::RelativePath("work/app".to_owned()));
}
