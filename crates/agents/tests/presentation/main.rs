//! The Agents module's event handlers, fed through the Provider module's `ActivitySource`.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod event_handlers;
