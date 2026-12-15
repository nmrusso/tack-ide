//! The Project module against real resources, on temporary directories: the filesystem
//! (`FsDirectoryInspector`), the SQLite database (`SqliteProjectRepository`), git and the
//! worktree watcher, all through `wiring`.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod folder_trust;
mod git_worktrees;
mod linked_worktree_folders;
mod real_directories;
mod sqlite_projects;
mod subfolder_project_reads;
mod support;
mod trusted_git_reads;
mod worktree_settings;
mod worktree_watcher;
