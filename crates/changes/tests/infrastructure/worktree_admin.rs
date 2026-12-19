//! The worktree side of the git port other modules use (the Project module lists and creates a
//! project's worktrees through it): `locked` is reported, `add_worktree` creates a linked
//! worktree on a new branch.

use std::path::Path;
use std::time::Duration;

use changes::wiring::restricted_cli_git;
use changes::{ChangesError, OpenedWorktree, Revision};

use crate::support::Repo;

const TIMEOUT: Duration = Duration::from_secs(15);

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_locked_worktree_is_reported_locked() {
    let repo = Repo::with_initial_commit();
    let alpha = repo.add_worktree("alpha");
    repo.git(&["worktree", "lock", alpha.to_str().expect("utf-8")]);

    let worktrees = restricted_cli_git(TIMEOUT)
        .worktrees(&repo.root)
        .expect("listed");

    let locked: Vec<(bool, bool)> = worktrees.iter().map(|w| (w.main, w.locked)).collect();
    assert_eq!(locked, [(true, false), (false, true)]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn add_worktree_creates_a_linked_worktree_on_a_new_branch() {
    let repo = Repo::with_initial_commit();
    let git = restricted_cli_git(TIMEOUT);
    let path = repo.root.join(".claude/worktrees/feature-x");

    git.add_worktree(&repo.root, &path, "feature-x")
        .expect("created");

    assert!(path.join("README.md").is_file(), "checked out");
    let worktrees = git.worktrees(&repo.root).expect("listed");
    let added = worktrees
        .iter()
        .find(|worktree| worktree.root == path.canonicalize().expect("exists"))
        .expect("listed");
    assert_eq!(added.branch.as_deref(), Some("feature-x"));
    assert!(!added.main);
    let branch = Revision::new("refs/heads/feature-x").expect("revision");
    assert!(
        git.resolve_commit(&OpenedWorktree::at(&repo.root), &branch)
            .expect("resolved")
            .is_some()
    );
}

#[test]
fn add_worktree_fails_when_the_branch_exists() {
    let repo = Repo::with_initial_commit();
    repo.git(&["branch", "taken"]);
    let path = repo.root.join(".claude/worktrees/taken");

    let result = restricted_cli_git(TIMEOUT).add_worktree(&repo.root, &path, "taken");

    assert!(
        matches!(result, Err(ChangesError::GitFailed { .. })),
        "{result:?}"
    );
    assert!(!Path::new(&path).exists());
}
