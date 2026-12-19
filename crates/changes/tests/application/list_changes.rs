use changes::{ChangeStatus, ChangesError, FileChange, LineCounts, ListChangesQuery};

use crate::fakes::{FEATURE, MAIN, change, fixture, path};

fn query(directory: &str) -> ListChangesQuery {
    ListChangesQuery {
        directory: directory.to_owned(),
    }
}

/// `FEATURE` on branch `feature` at `h1`, forked from `main` (`m1`) at `mb`.
fn feature_fixture() -> crate::fakes::Fixture {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("m1"));
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    fixture.git.commit(FEATURE, "main", "m1");
    fixture.git.merge_base("h1", "m1", "mb");
    fixture
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_uncommitted_and_on_branch_changes_with_status_and_counts() {
    let fixture = feature_fixture();
    fixture
        .git
        .locate_at("/work/app-feature/src", FEATURE, crate::fakes::REPO);
    fixture.git.uncommitted(
        FEATURE,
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
        .handle(query("/work/app-feature/src"))
        .expect("listed");

    assert_eq!(view.root, FEATURE);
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
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn without_the_base_branch_the_branch_group_is_empty() {
    let fixture = fixture();
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    fixture
        .git
        .uncommitted(FEATURE, vec![change(ChangeStatus::Modified, "a.rs", 1, 1)]);

    let view = fixture
        .handlers
        .list_changes
        .handle(query(FEATURE))
        .expect("listed");

    assert_eq!(view.base, "main");
    assert_eq!(view.merge_base, None);
    assert!(view.on_branch.is_empty());
    assert_eq!(view.uncommitted.len(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_base_is_found_on_origin_when_there_is_no_local_branch() {
    let fixture = fixture();
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    fixture.git.commit(FEATURE, "origin/main", "o1");
    fixture.git.merge_base("h1", "o1", "mb");
    fixture
        .git
        .committed("mb", "h1", vec![change(ChangeStatus::Added, "x.rs", 1, 0)]);

    let view = fixture
        .handlers
        .list_changes
        .handle(query(FEATURE))
        .expect("listed");

    assert_eq!(view.merge_base.as_deref(), Some("mb"));
    assert_eq!(view.on_branch.len(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn before_the_first_commit_only_uncommitted_changes_are_listed() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), None);
    fixture
        .git
        .uncommitted(MAIN, vec![change(ChangeStatus::Added, "README.md", 1, 0)]);

    let view = fixture
        .handlers
        .list_changes
        .handle(query(MAIN))
        .expect("listed");

    assert_eq!(view.head, None);
    assert_eq!(view.merge_base, None);
    assert!(view.on_branch.is_empty());
    assert_eq!(view.uncommitted.len(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_detached_head_has_no_branch() {
    let fixture = fixture();
    fixture.git.worktree(FEATURE, None, Some("h1"));

    let view = fixture
        .handlers
        .list_changes
        .handle(query(FEATURE))
        .expect("listed");

    assert_eq!(view.branch, None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_outside_git_has_nothing_to_compare() {
    let fixture = fixture();

    let error = fixture
        .handlers
        .list_changes
        .handle(query("/tmp/not-a-repo"))
        .expect_err("not a repo");

    assert_eq!(
        error,
        ChangesError::NotAGitRepository("/tmp/not-a-repo".to_owned())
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
