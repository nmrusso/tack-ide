//! Use cases of the Files module against in-memory fakes of its ports (a fake filesystem with
//! folders, files and symlinks, the operations on it, a watcher and a file-manager revealer).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod create_entries;
mod delete_entry;
mod duplicate_entry;
mod fakes;
mod find_files;
mod known_roots;
mod list_directory;
mod move_entry;
mod other_modules;
mod path_safety;
mod read_file;
mod rename_entry;
mod reveal_in_system;
mod watch_root;
mod write_file;
