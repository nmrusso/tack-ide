//! The Reviews module against real resources: a temporary SQLite database, a temporary git
//! repository, and the real Session, Agents and Changes modules with a fake `claude` script in a
//! real PTY (the real CLIs are never run).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod real_modules;
mod sqlite_review_comments;
mod support;
