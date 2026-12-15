//! Use cases of the Assist module against fakes of the engines (no real `claude` / `codex`),
//! the project's files and Settings → Assistant.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod cancel_assist;
mod errors;
mod fakes;
mod start_assist;
