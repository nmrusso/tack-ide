use std::path::Path;
use std::sync::Arc;

use changes::{ChangesError, CompareWorktreesQuery, ListChangesQuery, ListWorktreeChangesQuery};
use shared::KnownRoots;

use crate::fakes::{feature_root, fixture, main_root};

/// Only folders under `0` are known.
struct Only(&'static str);

impl KnownRoots for Only {
    fn contains(&self, path: &Path) -> bool {
        path.starts_with(self.0)
    }
}

#[test]
fn a_folder_that_is_no_open_project_nor_session_folder_is_refused() {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("m1"));
    fixture
        .handlers
        .restrict_roots_to(Arc::new(Only("/elsewhere")));

    let unknown = Err(ChangesError::UnknownRoot(main_root().to_owned()));
    assert_eq!(
        fixture
            .handlers
            .list_changes
            .handle(ListChangesQuery {
                directory: main_root().to_owned()
            })
            .map(|_| ()),
        unknown
    );
    assert_eq!(
        fixture
            .handlers
            .list_worktree_changes
            .handle(ListWorktreeChangesQuery {
                directory: main_root().to_owned()
            })
            .map(|_| ()),
        unknown
    );
    assert_eq!(
        fixture
            .handlers
            .compare_worktrees
            .handle(CompareWorktreesQuery {
                left: main_root().to_owned(),
                right: feature_root().to_owned(),
            })
            .map(|_| ()),
        unknown
    );
}

#[test]
fn another_worktree_of_a_known_folders_repository_can_be_compared_with_it() {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("m1"));
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("m1"));
    fixture
        .handlers
        .restrict_roots_to(Arc::new(Only(main_root())));

    assert!(
        fixture
            .handlers
            .compare_worktrees
            .handle(CompareWorktreesQuery {
                left: feature_root().to_owned(),
                right: main_root().to_owned(),
            })
            .is_ok()
    );
}
