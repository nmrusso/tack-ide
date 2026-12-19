use std::path::PathBuf;

use changes::{
    ChangesError, ChangesUpdated, ListChangesQuery, RefreshReason, SetBaseBranchCommand,
};
use test_support::drain;

use crate::fakes::{FEATURE, MAIN, REPO, fixture};

fn set(directory: &str, branch: &str) -> SetBaseBranchCommand {
    SetBaseBranchCommand {
        directory: directory.to_owned(),
        branch: branch.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_chosen_base_applies_to_every_worktree_of_the_repository() {
    let mut fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("m1"));
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    fixture.git.commit(MAIN, "develop", "d1");
    fixture.git.commit(FEATURE, "develop", "d1");
    fixture.git.merge_base("h1", "d1", "mb-dev");

    fixture
        .handlers
        .set_base_branch
        .handle(set(MAIN, "develop"))
        .expect("set");

    let view = fixture
        .handlers
        .list_changes
        .handle(ListChangesQuery {
            directory: FEATURE.to_owned(),
        })
        .expect("listed");
    assert_eq!(view.base, "develop");
    assert_eq!(view.merge_base.as_deref(), Some("mb-dev"));
    assert_eq!(
        drain(&mut fixture.updated),
        vec![ChangesUpdated {
            root: PathBuf::from(MAIN),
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
fn a_branch_that_does_not_exist_is_refused() {
    let mut fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("m1"));

    let error = fixture
        .handlers
        .set_base_branch
        .handle(set(MAIN, "nope"))
        .expect_err("unknown branch");

    assert_eq!(error, ChangesError::BaseBranchNotFound("nope".to_owned()));
    assert!(drain(&mut fixture.updated).is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_name_git_would_read_as_an_option_is_refused() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("m1"));

    let error = fixture
        .handlers
        .set_base_branch
        .handle(set(MAIN, "--output=/tmp/x"))
        .expect_err("invalid");

    assert_eq!(
        error,
        ChangesError::InvalidBranchName("--output=/tmp/x".to_owned())
    );
}
