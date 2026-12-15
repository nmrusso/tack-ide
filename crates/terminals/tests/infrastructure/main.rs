//! The Terminal module against real PTYs (`PortablePtyHost` through `wiring`), running `/bin/sh`.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers outside `#[test]` fns fail loudly on unexpected shapes"
)]

mod output_waits;
mod real_pty;
mod shutdown;
mod support;
