use std::path::Path;
use std::sync::Arc;

use changes::{ChangesError, CompareWorktreesQuery, ListChangesQuery, ListWorktreeChangesQuery};
use shared::KnownRoots;

use crate::fakes::{FEATURE, MAIN, fixture};

/// Only folders under `0` are known.
struct Only(&'static str);

impl KnownRoots for Only {
    fn contains(&self, path: &Path) -> bool {
        path.starts_with(self.0)
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_that_is_no_open_project_nor_session_folder_is_refused() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("m1"));
    fixture
        .handlers
        .restrict_roots_to(Arc::new(Only("/elsewhere")));

    let unknown = Err(ChangesError::UnknownRoot(MAIN.to_owned()));
    assert_eq!(
        fixture
            .handlers
            .list_changes
            .handle(ListChangesQuery {
                directory: MAIN.to_owned()
            })
            .map(|_| ()),
        unknown
    );
    assert_eq!(
        fixture
            .handlers
            .list_worktree_changes
            .handle(ListWorktreeChangesQuery {
                directory: MAIN.to_owned()
            })
            .map(|_| ()),
        unknown
    );
    assert_eq!(
        fixture
            .handlers
            .compare_worktrees
            .handle(CompareWorktreesQuery {
                left: MAIN.to_owned(),
                right: FEATURE.to_owned(),
            })
            .map(|_| ()),
        unknown
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn another_worktree_of_a_known_folders_repository_can_be_compared_with_it() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("m1"));
    fixture.git.worktree(FEATURE, Some("feature"), Some("m1"));
    fixture.handlers.restrict_roots_to(Arc::new(Only(MAIN)));

    assert!(
        fixture
            .handlers
            .compare_worktrees
            .handle(CompareWorktreesQuery {
                left: FEATURE.to_owned(),
                right: MAIN.to_owned(),
            })
            .is_ok()
    );
}
