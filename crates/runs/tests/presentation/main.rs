//! The Runs module's event handlers: events on real buses, its ports faked.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod command_errors;
mod event_handlers;
mod exit_dispatch;
#[path = "../application/fakes.rs"]
#[expect(
    dead_code,
    reason = "shared with the application tests; this binary uses only part of it"
)]
mod fakes;
