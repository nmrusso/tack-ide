use std::fs;
use std::path::Path;

use changes::ListWorktreeChangesQuery;

use crate::support::{Repo, commit_all_in, handlers, write_in};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_every_worktree_and_flags_files_changed_in_two_or_more() {
    let repo = Repo::with_initial_commit();
    let alpha = repo.add_worktree("alpha");
    let beta = repo.add_worktree("beta");
    // alpha commits a change to lib.rs; beta edits it without committing: at risk.
    write_in(&alpha, "src/lib.rs", "pub fn alpha() {}\n");
    commit_all_in(&alpha, "alpha");
    write_in(&beta, "src/lib.rs", "pub fn beta() {}\n");
    write_in(&beta, "beta-only.rs", "b\n");
    // Only the main worktree touches the README.
    repo.write("README.md", "# changed\n");

    let view = handlers()
        .list_worktree_changes
        .handle(ListWorktreeChangesQuery {
            directory: beta.display().to_string(),
        })
        .expect("overview");

    let roots: Vec<_> = view
        .worktrees
        .iter()
        .map(|w| w.worktree.root.clone())
        .collect();
    assert_eq!(
        roots,
        [
            repo.dir(),
            alpha.display().to_string(),
            beta.display().to_string()
        ]
    );
    assert!(view.worktrees[0].worktree.main);
    assert_eq!(view.worktrees[1].worktree.branch.as_deref(), Some("alpha"));
    let alpha_changes = view.worktrees[1]
        .changes
        .as_ref()
        .expect("alpha checked out");
    assert_eq!(alpha_changes.on_branch[0].path, "src/lib.rs");
    assert_eq!(view.at_risk_files.len(), 1);
    assert_eq!(view.at_risk_files[0].path, "src/lib.rs");
    assert_eq!(
        view.at_risk_files[0].worktrees,
        [alpha.display().to_string(), beta.display().to_string()]
    );
    assert!(
        Path::new(&view.repository).ends_with(".git"),
        "{}",
        view.repository
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_worktree_whose_folder_was_deleted_is_listed_as_unavailable() {
    let repo = Repo::with_initial_commit();
    let gone = repo.add_worktree("gone");
    fs::remove_dir_all(&gone).expect("delete worktree folder");

    let view = handlers()
        .list_worktree_changes
        .handle(ListWorktreeChangesQuery {
            directory: repo.dir(),
        })
        .expect("overview");

    assert_eq!(view.worktrees.len(), 2);
    assert!(!view.worktrees[1].worktree.available);
    assert!(view.worktrees[1].changes.is_none());
}
