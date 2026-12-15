//! The Session module's entry points: event handlers on real buses (its own included) and Tauri
//! commands on Tauri's mock runtime with the log captured, its ports faked.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod commands;
mod event_handlers;
#[path = "../application/fakes.rs"]
#[expect(
    dead_code,
    reason = "shared with the application tests; this binary uses only part of it"
)]
mod fakes;
