//! The Provider module against real resources (through `wiring`): fake `claude` / `codex`
//! scripts on a temporary `PATH` (`PathBinaryLocator`), temporary Codex homes
//! (`CodexRolloutLocator`, `CodexModelCache`) and Claude folders
//! (`ClaudeProjectsConversationLocator`), and the hook listener on a temporary Unix socket (a
//! named pipe on Windows) fed with the
//! payloads `claude 2.1.346` really sends (and Codex's documented `notify` payload). The real
//! CLIs are never run and neither `~/.codex` nor `~/.claude` is ever read.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers outside `#[test]` fns fail loudly on unexpected shapes"
)]

mod claude_conversation_locator;
mod claude_hook_contract;
mod codex_model_cache;
mod codex_notify_contract;
mod codex_rollout_locator;
mod hook_decisions;
mod hook_listener;
mod hook_settings_file;
// The named pipe's own (Windows only: a Unix socket has none of it).
#[cfg(windows)]
mod hook_pipe;
// The socket file's own (Unix only: its modes and folder need `std::os::unix`; a pipe has none).
#[cfg(unix)]
mod hook_socket_files;
mod hook_support;
mod path_binary_locator;
mod support;
