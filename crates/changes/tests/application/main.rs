//! Use cases of the Changes module against an in-memory fake of the git port.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod compare_worktrees;
mod fakes;
mod follow_changes;
mod known_roots;
mod list_changes;
mod list_pushed_changes;
mod list_worktree_changes;
mod read_file_at_revision;
mod read_file_line_changes;
mod read_worktree_file_status;
mod refresh_changes;
mod set_base_branch;
mod slow_watch;
