//! The Changes module against the real `git` CLI (`CliGit` through `wiring`), on
//! temporary repositories with worktrees. Real repositories are never touched.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod changes_refresh;
mod compare;
mod default_branch;
mod file_status;
mod files;
mod git_process;
mod git_state_watcher;
mod list_changes;
mod overview;
mod pushed_changes;
mod repository_config;
mod support;
mod worktree_admin;
