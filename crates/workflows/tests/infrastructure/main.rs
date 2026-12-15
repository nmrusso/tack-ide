//! The Workflows module against the real filesystem, `git` and file watching (through
//! `wiring`), on temporary repositories with worktrees; plus a fixture copy of this repository's own profile.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod detection;
mod dogfood;
mod git_worktrees;
mod large_changelog;
mod listing_limits;
mod ordinary_repository;
mod profile_files;
mod stored_workflows;
mod support;
mod ticket_detection;
mod watching;
