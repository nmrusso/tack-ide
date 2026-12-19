use std::path::Path;
use std::sync::Arc;

use language::LanguageError;
use shared::KnownRoots;

use crate::fakes::{MAIN_RS, ROOT, fixture, open_command};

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
fn no_server_starts_in_a_root_that_is_no_open_project_nor_session_folder() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    fixture
        .handlers
        .restrict_roots_to(Arc::new(Only("/elsewhere")));

    let opened = fixture
        .handlers
        .open_language_document
        .handle(open_command(ROOT, "rust", MAIN_RS));

    assert_eq!(
        opened.err(),
        Some(LanguageError::UnknownRoot(ROOT.to_owned()))
    );
    assert!(fixture.launcher.started_servers().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_known_root_gets_its_server() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    fixture.handlers.restrict_roots_to(Arc::new(Only(ROOT)));

    fixture.ready(ROOT, "rust", MAIN_RS);
}
