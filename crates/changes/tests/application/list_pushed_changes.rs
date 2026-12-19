use changes::{ChangeStatus, ChangesError, CommitsApart, ListPushedChangesQuery};

use crate::fakes::{FEATURE, Fixture, MAIN, change, fixture};

const PUSHED: &str = "refs/remotes/origin/feature";
const BASE: &str = "refs/remotes/origin/main";

/// The pull request of `feature` into `main`, whose last commit on the host is `on_host`.
fn query(on_host: Option<&str>) -> ListPushedChangesQuery {
    ListPushedChangesQuery {
        directory: FEATURE.to_owned(),
        branch: "feature".to_owned(),
        base: "main".to_owned(),
        head_commit: on_host.map(str::to_owned),
        with_files: true,
    }
}

/// `feature` pushed at `p1`, forked from the remote `main` (`m1`) at `mb`; two local commits on top.
fn pushed_fixture() -> Fixture {
    let fixture = fixture();
    let git = &fixture.git;
    git.worktree(MAIN, Some("main"), Some("local-main"));
    git.worktree(FEATURE, Some("feature"), Some("l2"));
    git.commit(FEATURE, "refs/heads/feature", "l2");
    git.commit(FEATURE, PUSHED, "p1");
    git.commit(FEATURE, BASE, "m1");
    git.merge_base("p1", "m1", "mb");
    git.committed(
        "mb",
        "p1",
        vec![change(ChangeStatus::Modified, "src/lib.rs", 3, 1)],
    );
    git.commits_apart(
        "l2",
        "p1",
        CommitsApart {
            only_left: 2,
            only_right: 0,
        },
    );
    fixture
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_what_was_pushed_never_the_local_commits_nor_the_working_tree() {
    let fixture = pushed_fixture();
    fixture.git.uncommitted(
        FEATURE,
        vec![change(ChangeStatus::Added, "notes.txt", 2, 0)],
    );

    let view = fixture
        .handlers
        .list_pushed_changes
        .handle(query(Some("p1")))
        .expect("listed");

    let json = serde_json::to_value(&view).expect("serializable");
    assert_eq!(json["root"], FEATURE);
    assert_eq!(json["head"], "p1");
    assert_eq!(json["mergeBase"], "mb");
    assert_eq!(json["isOutdated"], false);
    assert_eq!((view.not_pushed, view.not_here), (2, 0));
    assert_eq!(view.files.len(), 1);
    assert_eq!(json["files"][0]["path"], "src/lib.rs");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn how_the_branch_stands_takes_no_files() {
    let view = pushed_fixture()
        .handlers
        .list_pushed_changes
        .handle(ListPushedChangesQuery {
            with_files: false,
            ..query(Some("newer"))
        })
        .expect("read");

    assert_eq!((view.not_pushed, view.not_here), (2, 0));
    assert!(view.is_outdated);
    assert_eq!(view.head.as_deref(), Some("p1"));
    assert_eq!((view.merge_base, view.files), (None, Vec::new()));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn says_it_is_out_of_date_when_the_hosts_last_commit_is_not_here() {
    let view = pushed_fixture()
        .handlers
        .list_pushed_changes
        .handle(query(Some("newer")))
        .expect("listed");
    assert!(view.is_outdated);
    assert_eq!(view.files.len(), 1, "what is here is still listed");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_host_asked_before_the_last_push_does_not_make_it_out_of_date() {
    let fixture = pushed_fixture();
    fixture.git.commit(FEATURE, "p0", "p0");
    fixture.git.merge_base("p1", "p0", "p0");

    let handler = &fixture.handlers.list_pushed_changes;

    assert!(
        !handler
            .handle(query(Some("p0")))
            .expect("listed")
            .is_outdated
    );
    assert!(!handler.handle(query(None)).expect("listed").is_outdated);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_branch_rewritten_on_the_host_is_out_of_date_though_its_commit_is_here() {
    let fixture = pushed_fixture();
    fixture.git.commit(FEATURE, "r1", "r1");
    fixture.git.merge_base("p1", "r1", "mb");
    let view = fixture
        .handlers
        .list_pushed_changes
        .handle(query(Some("r1")))
        .expect("listed");
    assert!(view.is_outdated);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn says_which_remote_branch_is_not_here() {
    let fixture = fixture();
    fixture.git.worktree(FEATURE, Some("feature"), Some("l1"));
    let handler = &fixture.handlers.list_pushed_changes;

    let nothing = handler.handle(query(Some("p1"))).expect("listed");
    assert_eq!((nothing.head, nothing.merge_base), (None, None));
    assert!(nothing.is_outdated && nothing.files.is_empty());

    fixture.git.commit(FEATURE, PUSHED, "p1");
    let no_base = handler.handle(query(Some("p1"))).expect("listed");
    assert_eq!(no_base.head.as_deref(), Some("p1"));
    assert_eq!(no_base.merge_base, None);
    assert!(!no_base.is_outdated && no_base.files.is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn refuses_what_is_no_branch_or_commit_name() {
    let handler = fixture().handlers.list_pushed_changes;
    let bad_branch = ListPushedChangesQuery {
        branch: "--output=x".to_owned(),
        ..query(None)
    };
    let bad_base = ListPushedChangesQuery {
        base: "a..b".to_owned(),
        ..query(None)
    };
    assert_eq!(
        handler.handle(bad_branch).map(|_| ()),
        Err(ChangesError::InvalidBranchName("--output=x".to_owned()))
    );
    assert_eq!(
        handler.handle(bad_base).map(|_| ()),
        Err(ChangesError::InvalidBranchName("a..b".to_owned()))
    );
    assert_eq!(
        handler.handle(query(Some("-p"))).map(|_| ()),
        Err(ChangesError::InvalidRevision("-p".to_owned()))
    );
}
