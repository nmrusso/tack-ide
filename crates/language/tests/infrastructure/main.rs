//! The Language module against real processes (`StdioLanguageServerLauncher` and the `PATH`
//! locator through `wiring`), running a fake language server (`test_support`'s fake program in its `lsp` role).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers outside `#[test]` fns fail loudly on a timeout"
)]

mod launcher;
mod lifecycle;
mod real_server;
mod support;
mod unread_messages;
mod unused_server_check;
