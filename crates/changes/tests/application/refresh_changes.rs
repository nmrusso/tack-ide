use std::path::PathBuf;

use changes::{ChangesError, ChangesUpdated, RefreshChangesCommand, RefreshReason};
use test_support::drain;

use crate::fakes::{FEATURE, REPO, fixture};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn announces_that_the_worktree_changes_may_be_different() {
    let mut fixture = fixture();
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    fixture
        .git
        .locate_at("/work/app-feature/src", FEATURE, REPO);

    fixture
        .handlers
        .refresh_changes
        .handle(RefreshChangesCommand {
            directory: "/work/app-feature/src".to_owned(),
        })
        .expect("refreshed");

    assert_eq!(
        drain(&mut fixture.updated),
        vec![ChangesUpdated {
            root: PathBuf::from(FEATURE),
            repository: PathBuf::from(REPO),
            reasons: vec![RefreshReason::OnDemand],
        }]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_outside_git_publishes_nothing() {
    let mut fixture = fixture();

    let error = fixture
        .handlers
        .refresh_changes
        .handle(RefreshChangesCommand {
            directory: "/tmp/plain".to_owned(),
        })
        .expect_err("not a repo");

    assert_eq!(
        error,
        ChangesError::NotAGitRepository("/tmp/plain".to_owned())
    );
    assert!(drain(&mut fixture.updated).is_empty());
}
