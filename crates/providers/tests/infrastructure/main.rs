//! The Provider module against real resources (through `wiring`): fake `claude` / `codex`
//! scripts on a temporary `PATH` (`PathBinaryLocator`), temporary Codex homes
//! (`CodexRolloutLocator`, `CodexModelCache`), and the hook socket listener on a temporary Unix socket fed with the
//! payloads `claude 2.1.346` really sends (and Codex's documented `notify` payload). The real
//! CLIs are never run and `~/.codex` is never read.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
// The helpers that panic are the hook socket's (Unix only).
#![cfg_attr(
    unix,
    expect(
        clippy::panic,
        reason = "test helpers outside `#[test]` fns fail loudly on unexpected shapes"
    )
)]

// The hook socket's tests (the listener, its decisions, and the payload contracts fed through
// it) need Unix sockets, which do not compile on Windows: Unix only until Windows has a hook
// transport of its own.
#[cfg(unix)]
mod claude_hook_contract;
mod codex_model_cache;
#[cfg(unix)]
mod codex_notify_contract;
mod codex_rollout_locator;
#[cfg(unix)]
mod hook_decisions;
#[cfg(unix)]
mod hook_listener;
#[cfg(unix)]
mod hook_support;
mod path_binary_locator;
mod support;
