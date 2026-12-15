//! The Provider module against real resources (through `wiring`): fake `claude` / `codex`
//! scripts on a temporary `PATH` (`PathBinaryLocator`), temporary Codex homes
//! (`CodexRolloutLocator`, `CodexModelCache`), and the hook socket listener on a temporary Unix socket fed with the
//! payloads `claude 2.1.346` really sends (and Codex's documented `notify` payload). The real
//! CLIs are never run and `~/.codex` is never read.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers outside `#[test]` fns fail loudly on unexpected shapes"
)]

mod claude_hook_contract;
mod codex_model_cache;
mod codex_notify_contract;
mod codex_rollout_locator;
mod hook_decisions;
mod hook_listener;
mod hook_support;
mod path_binary_locator;
mod support;
