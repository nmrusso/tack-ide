//! What other modules ask of the Files module: following a root whatever the page does, and
//! reading a file outside every root that they vouch for.

use std::sync::Arc;

use files::{
    FilesError, HoldRootCommand, LetGoRootCommand, ReadExactFileQuery, UnwatchAllRootsCommand,
    WatchRootCommand,
};
use serde_json::json;
use shared::KnownRoots;
use test_support::{abs, abs_path};

use crate::fakes::{fixture, root};

fn hold(root: &str) -> HoldRootCommand {
    HoldRootCommand { root: root.into() }
}

#[test]
fn a_held_root_stays_watched_when_the_page_goes() {
    let fixture = fixture();
    fixture.fs.link("/work/link", &root());
    fixture
        .handlers
        .watch_root
        .handle(WatchRootCommand { root: root() })
        .expect("the page watches it");

    let held = fixture
        .handlers
        .hold_root
        .handle(&hold(&abs("/work/link")))
        .expect("held");
    fixture
        .handlers
        .unwatch_all_roots
        .handle(UnwatchAllRootsCommand);

    assert_eq!(held, abs_path("/work/app"), "the root the events carry");
    assert_eq!(fixture.watcher.watching.lock().expect("lock").len(), 1);

    fixture
        .handlers
        .let_go_root
        .handle(LetGoRootCommand { root: held })
        .expect("let go");
    assert!(fixture.watcher.watching.lock().expect("lock").is_empty());
    assert_eq!(
        *fixture.watcher.calls.lock().expect("lock"),
        [format!("watch {}", root()), format!("unwatch {}", root())],
        "one watch for both"
    );
}

#[test]
fn only_a_known_root_is_held() {
    struct Nothing;
    impl KnownRoots for Nothing {
        fn contains(&self, _: &std::path::Path) -> bool {
            false
        }
    }
    let fixture = fixture();
    fixture.handlers.restrict_roots_to(Arc::new(Nothing));

    assert_eq!(
        fixture.handlers.hold_root.handle(&hold(&root())),
        Err(FilesError::UnknownRoot(root()))
    );
}

#[test]
fn an_exact_file_is_read_outside_every_root_but_never_through_a_link() {
    let fixture = fixture();
    fixture.fs.bytes(
        "/outside/shot.png",
        vec![137, 80, 78, 71, 13, 10, 26, 10, 0],
    );
    fixture.fs.link("/outside/link.txt", "/outside/secret.txt");
    let mut screen = b"\x89PNG\r\n\x1a\n".to_vec();
    screen.resize(6 * 1024 * 1024, 0);
    fixture.fs.bytes("/outside/screen.png", screen);
    fixture
        .fs
        .bytes("/outside/huge.txt", vec![b'a'; 5 * 1024 * 1024 + 1]);
    let read = |path: &str| {
        fixture
            .handlers
            .read_exact_file
            .handle(&ReadExactFileQuery {
                path: abs_path(path),
            })
    };
    let json = |path: &str| serde_json::to_value(read(path).expect("read")).expect("json");

    assert_eq!(json("/outside/secret.txt")["content"], json!("secret"));
    assert_eq!(json("/outside/shot.png")["kind"], json!("image"));
    assert_eq!(json("/outside/screen.png")["kind"], json!("image"));
    assert_eq!(json("/outside/huge.txt")["kind"], json!("tooLarge"));
    assert_eq!(
        read("/outside/link.txt"),
        Err(FilesError::NotAFile(abs("/outside/link.txt")))
    );
    assert_eq!(read("/outside"), Err(FilesError::NotAFile(abs("/outside"))));
    assert!(matches!(
        read("/outside/gone.txt"),
        Err(FilesError::NotFound(_))
    ));
}
