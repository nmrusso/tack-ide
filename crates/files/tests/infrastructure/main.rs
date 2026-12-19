//! The Files module against the real filesystem (`IgnoreFileSystem`, `StdFileOperations`,
//! `NotifyFileWatcher` through `wiring`), on temporary directories only. The trash test runs in
//! a child process whose trash lives inside its temporary directory, so no test ever touches
//! the user's files or trash (the macOS and Windows ones, which cannot be moved, run only when
//! asked for, on CI). The file manager is replaced by a fake: no window ever opens.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod atomic_save;
mod capped_read;
mod entry_watcher;
// Explorer and its command line are Windows'.
#[cfg(windows)]
mod explorer_reveal;
mod ignore_file_bounds;
mod ignore_matchers;
mod ignore_parity;
mod large_tree;
mod path_escapes;
mod real_files;
mod real_listing;
mod real_operations;
mod reveal;
mod save_strategy;
mod support;
mod swapped_folders;
mod trash;
mod watch_limits;
mod watcher;
