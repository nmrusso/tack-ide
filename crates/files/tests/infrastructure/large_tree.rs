//! A tree of thousands of folders watched and let go again and again, whole or by its entries:
//! nothing crashes, a change deep down is still reported and one in an ignored folder is not.
//! On macOS a watch per folder used to rebuild the FSEvents stream once per folder (every path
//! again each time), which crashed the process on a tree this size.

use std::fs;
use std::path::PathBuf;

use files::wiring::debounced_file_watcher;
use files::{FileRoot, UnwatchRootCommand, WatchRootCommand};
use shared::{BroadcastEventBus, EventBus};

use crate::support::{SETTLE, Scratch, WINDOWS, changed_paths, no_environment, real};

const FOLDERS: usize = 1500;
const ROUNDS: usize = 3;
const DEEP: &str = "src/a/b/c/d/e/f/g/h/i/j/deep.txt";
const IGNORED: &str = "build/out/x/y.txt";

/// `src/` with `FOLDERS` folders of one file each, a folder ten levels down, and an ignored
/// `build/` with folders of its own.
fn large_tree() -> Scratch {
    let scratch = Scratch::new();
    scratch.write(".gitignore", "build/\n");
    for n in 0..FOLDERS {
        scratch.write(&format!("src/m{n}/mod.rs"), "");
    }
    scratch.write(DEEP, "deep");
    scratch.write(IGNORED, "ignored");
    scratch
}

#[test]
fn a_large_tree_watched_and_unwatched_again_reports_its_deep_changes_only() {
    let scratch = large_tree();
    let mut real = real();
    let (deep, ignored) = (scratch.root().join(DEEP), scratch.root().join(IGNORED));

    for round in 0..ROUNDS {
        real.handlers
            .watch_root
            .handle(WatchRootCommand {
                root: scratch.root_str(),
            })
            .expect("watching");

        fs::write(&ignored, format!("rebuilt {round}")).expect("ignored write");
        fs::write(&deep, format!("changed {round}")).expect("deep write");
        let mut paths = changed_paths(&mut real.changes, test_support::TIMEOUT, |paths| {
            paths.contains(&deep)
        });
        paths.extend(changed_paths(&mut real.changes, SETTLE, |_| false));

        assert!(paths.contains(&deep), "round {round}: {paths:?}");
        // Under the ignored folder; its own entry may change (Windows reports it).
        let build = scratch.root().join("build");
        let leaked: Vec<&PathBuf> = paths
            .iter()
            .filter(|path| path.starts_with(&build) && **path != build)
            .collect();
        assert!(leaked.is_empty(), "round {round}: {leaked:?}");
        real.handlers
            .unwatch_root
            .handle(UnwatchRootCommand {
                root: scratch.root_str(),
            })
            .expect("unwatched");
    }
}

#[test]
fn following_other_entries_of_a_large_tree_lets_its_folders_go_one_by_one() {
    let scratch = large_tree();
    scratch.write("docs/guide.md", "guide");
    let bus = std::sync::Arc::new(BroadcastEventBus::default());
    let mut changes = bus.subscribe();
    let watcher = debounced_file_watcher(bus, WINDOWS, no_environment());
    let root = FileRoot::new(scratch.root()).expect("absolute");
    let (deep, guide) = (
        scratch.root().join(DEEP),
        scratch.root().join("docs/guide.md"),
    );

    for round in 0..ROUNDS {
        // Every folder of `src/` watched, then let go for `docs/`, then watched again.
        watcher
            .watch_entries(&root, &["src".to_owned()])
            .expect("src followed");
        watcher
            .watch_entries(&root, &["docs".to_owned()])
            .expect("docs followed");
        watcher
            .watch_entries(&root, &["src".to_owned()])
            .expect("src followed again");

        fs::write(&guide, format!("edited {round}")).expect("guide write");
        fs::write(&deep, format!("changed {round}")).expect("deep write");
        let mut paths = changed_paths(&mut changes, test_support::TIMEOUT, |paths| {
            paths.contains(&deep)
        });
        paths.extend(changed_paths(&mut changes, SETTLE, |_| false));

        assert!(paths.contains(&deep), "round {round}: {paths:?}");
        assert!(!paths.contains(&guide), "round {round}: {paths:?}");
    }
    watcher.unwatch(&root);
}
