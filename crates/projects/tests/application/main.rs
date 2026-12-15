//! Use cases of the Project module against in-memory fakes of its ports (filesystem, git,
//! worktree watcher).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod close_project;
mod fakes;
mod folder_trust;
mod list_open_projects;
mod list_recent_projects;
mod open_project;
mod project_worktrees;
mod update_project_settings;
