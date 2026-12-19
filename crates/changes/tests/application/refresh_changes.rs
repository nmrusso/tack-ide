use std::path::PathBuf;

use changes::{ChangesError, ChangesUpdated, RefreshChangesCommand, RefreshReason};
use test_support::drain;

use crate::fakes::{REPO, feature_root, fixture};
use test_support::abs;

#[test]
fn announces_that_the_worktree_changes_may_be_different() {
    let mut fixture = fixture();
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));
    fixture
        .git
        .locate_at(&abs("/work/app-feature/src"), feature_root(), REPO);

    fixture
        .handlers
        .refresh_changes
        .handle(RefreshChangesCommand {
            directory: abs("/work/app-feature/src"),
        })
        .expect("refreshed");

    assert_eq!(
        drain(&mut fixture.updated),
        vec![ChangesUpdated {
            root: PathBuf::from(feature_root()),
            repository: PathBuf::from(REPO),
            reasons: vec![RefreshReason::OnDemand],
        }]
    );
}

#[test]
fn a_folder_outside_git_publishes_nothing() {
    let mut fixture = fixture();

    let error = fixture
        .handlers
        .refresh_changes
        .handle(RefreshChangesCommand {
            directory: abs("/tmp/plain"),
        })
        .expect_err("not a repo");

    assert_eq!(error, ChangesError::NotAGitRepository(abs("/tmp/plain")));
    assert!(drain(&mut fixture.updated).is_empty());
}
