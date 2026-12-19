//! The Session module against real resources: wired to the real Project, Provider and Terminal
//! modules (fake `claude` / `codex` scripts on a temporary search path run in real PTYs; the
//! real CLIs are never run), persisted in a temporary SQLite database, and the app's real hook
//! socket fed with recorded provider payloads.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers outside `#[test]` fns fail loudly on unexpected shapes"
)]

mod activity_mapping;
mod activity_status;
mod batch_file_clis;
mod hook_frames;
mod linked_worktree_folders;
mod real_session;
mod send_to_session;
mod session_location;
mod sqlite_session_sets;
mod sqlite_sessions;
mod support;
