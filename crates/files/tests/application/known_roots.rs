use std::path::Path;
use std::sync::Arc;

use files::{FilesError, ListDirectoryQuery, UnwatchRootCommand, WatchRootCommand};
use shared::KnownRoots;

use crate::fakes::{ROOT, fixture};

/// Only folders under `0` are known.
struct Only(&'static str);

impl KnownRoots for Only {
    fn contains(&self, path: &Path) -> bool {
        path.starts_with(self.0)
    }
}

fn listing() -> ListDirectoryQuery {
    ListDirectoryQuery {
        root: ROOT.to_owned(),
        path: String::new(),
        show_hidden: false,
        show_ignored: false,
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_root_that_is_no_open_project_nor_session_folder_is_refused() {
    let fixture = fixture();
    fixture
        .handlers
        .restrict_roots_to(Arc::new(Only("/elsewhere")));

    assert_eq!(
        fixture.handlers.list_directory.handle(listing()),
        Err(FilesError::UnknownRoot(ROOT.to_owned()))
    );
    assert_eq!(
        fixture.handlers.watch_root.handle(WatchRootCommand {
            root: ROOT.to_owned()
        }),
        Err(FilesError::UnknownRoot(ROOT.to_owned()))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_known_root_is_served_and_any_root_can_still_be_unwatched() {
    let fixture = fixture();
    fixture.handlers.restrict_roots_to(Arc::new(Only(ROOT)));
    fixture
        .handlers
        .watch_root
        .handle(WatchRootCommand {
            root: ROOT.to_owned(),
        })
        .expect("a known root is watched");
    assert!(fixture.handlers.list_directory.handle(listing()).is_ok());

    // The project closed: it is no longer known, but its watcher must still be released.
    fixture
        .handlers
        .restrict_roots_to(Arc::new(Only("/elsewhere")));
    assert_eq!(
        fixture.handlers.unwatch_root.handle(UnwatchRootCommand {
            root: ROOT.to_owned()
        }),
        Ok(())
    );
}
