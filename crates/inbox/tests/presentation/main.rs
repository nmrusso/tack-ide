//! The Inbox module's event handlers, fed through the Provider module's `ActivitySource` and the
//! Session module's bus.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod event_handlers;
