use std::path::PathBuf;

use changes::{
    ChangesError, ChangesUpdated, ListChangesQuery, RefreshReason, SetBaseBranchCommand,
};
use test_support::drain;

use crate::fakes::{REPO, feature_root, fixture, main_root};

fn set(directory: &str, branch: &str) -> SetBaseBranchCommand {
    SetBaseBranchCommand {
        directory: directory.to_owned(),
        branch: branch.to_owned(),
    }
}

#[test]
fn the_chosen_base_applies_to_every_worktree_of_the_repository() {
    let mut fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("m1"));
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));
    fixture.git.commit(main_root(), "develop", "d1");
    fixture.git.commit(feature_root(), "develop", "d1");
    fixture.git.merge_base("h1", "d1", "mb-dev");

    fixture
        .handlers
        .set_base_branch
        .handle(set(main_root(), "develop"))
        .expect("set");

    let view = fixture
        .handlers
        .list_changes
        .handle(ListChangesQuery {
            directory: feature_root().to_owned(),
        })
        .expect("listed");
    assert_eq!(view.base, "develop");
    assert_eq!(view.merge_base.as_deref(), Some("mb-dev"));
    assert_eq!(
        drain(&mut fixture.updated),
        vec![ChangesUpdated {
            root: PathBuf::from(main_root()),
            repository: PathBuf::from(REPO),
            reasons: vec![RefreshReason::OnDemand],
        }]
    );
}

#[test]
fn a_branch_that_does_not_exist_is_refused() {
    let mut fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("m1"));

    let error = fixture
        .handlers
        .set_base_branch
        .handle(set(main_root(), "nope"))
        .expect_err("unknown branch");

    assert_eq!(error, ChangesError::BaseBranchNotFound("nope".to_owned()));
    assert!(drain(&mut fixture.updated).is_empty());
}

#[test]
fn a_name_git_would_read_as_an_option_is_refused() {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("m1"));

    let error = fixture
        .handlers
        .set_base_branch
        .handle(set(main_root(), "--output=/tmp/x"))
        .expect_err("invalid");

    assert_eq!(
        error,
        ChangesError::InvalidBranchName("--output=/tmp/x".to_owned())
    );
}
