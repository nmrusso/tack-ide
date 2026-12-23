//! The Documents module's event handlers: events on real buses, its ports faked.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod event_handlers;
#[path = "../application/fakes.rs"]
#[expect(
    dead_code,
    reason = "shared with the application tests; this binary uses only part of it"
)]
mod fakes;
