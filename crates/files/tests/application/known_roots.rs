use std::path::{Path, PathBuf};
use std::sync::Arc;

use files::{FilesError, ListDirectoryQuery, UnwatchRootCommand, WatchRootCommand};
use shared::KnownRoots;
use test_support::abs_path;

use crate::fakes::{fixture, root};

/// Only folders under `0` are known.
struct Only(PathBuf);

impl KnownRoots for Only {
    fn contains(&self, path: &Path) -> bool {
        path.starts_with(&self.0)
    }
}

fn listing() -> ListDirectoryQuery {
    ListDirectoryQuery {
        root: root(),
        path: String::new(),
        show_hidden: false,
        show_ignored: false,
    }
}

#[test]
fn a_root_that_is_no_open_project_nor_session_folder_is_refused() {
    let fixture = fixture();
    fixture
        .handlers
        .restrict_roots_to(Arc::new(Only(abs_path("/elsewhere"))));

    assert_eq!(
        fixture.handlers.list_directory.handle(listing()),
        Err(FilesError::UnknownRoot(root()))
    );
    assert_eq!(
        fixture
            .handlers
            .watch_root
            .handle(WatchRootCommand { root: root() }),
        Err(FilesError::UnknownRoot(root()))
    );
}

#[test]
fn a_known_root_is_served_and_any_root_can_still_be_unwatched() {
    let fixture = fixture();
    fixture
        .handlers
        .restrict_roots_to(Arc::new(Only(root().into())));
    fixture
        .handlers
        .watch_root
        .handle(WatchRootCommand { root: root() })
        .expect("a known root is watched");
    assert!(fixture.handlers.list_directory.handle(listing()).is_ok());

    // The project closed: it is no longer known, but its watcher must still be released.
    fixture
        .handlers
        .restrict_roots_to(Arc::new(Only(abs_path("/elsewhere"))));
    assert_eq!(
        fixture
            .handlers
            .unwatch_root
            .handle(UnwatchRootCommand { root: root() }),
        Ok(())
    );
}
