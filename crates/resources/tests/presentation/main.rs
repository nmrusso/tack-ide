//! The Resources module's Tauri commands, driven on Tauri's mock runtime with fakes of its ports
//! and the log captured: a failed command is reported once, at its boundary.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod commands;
