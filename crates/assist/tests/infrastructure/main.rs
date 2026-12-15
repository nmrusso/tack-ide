//! The Assist module's adapters against real resources: the engines run a fake `claude` /
//! `codex` script that prints recorded-shape JSON streams (never the real CLIs), the project
//! files are real temporary folders, and the whole module is wired with in-memory settings.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers outside `#[test]` fns fail loudly on unexpected shapes"
)]

mod claude_headless;
mod cli_process;
mod codex_exec;
mod module_wiring;
mod project_files;
mod support;
