//! The Project module's event handlers, started through `wiring` on a single-threaded async
//! runtime with fakes of its ports: what they dispatch runs on the blocking pool, never on the
//! async worker.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod event_handlers;
