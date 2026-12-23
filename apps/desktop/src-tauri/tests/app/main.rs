//! The desktop app's integration tests, linked into one test binary: each file under `tests/` is
//! a binary of its own that links the whole app, so one binary instead of one per file saves the
//! link time and disk of every extra copy.
//!
//! Tests that need a process of their own stay as separate binaries next to this folder:
//! `signals.rs` (process-wide signal handlers, signals sent to this process), `logging.rs` (the
//! process-global logger, installed once per process), `watchers_shutdown.rs` (counts this
//! process's threads by name), `instance_lock.rs` and `legacy_data.rs` (a child forked by another
//! test inherits a held lock until it execs).

/// Where the app's own UI is served from on this platform (`tauri://localhost`, or
/// `http://tauri.localhost` on Windows): the URL the IPC requests of its webviews carry.
const APP_URL: &str = tack_ide_lib::navigation_guards::BundleOrigin::of_this_platform(false).url();

mod activity;
mod agent_commands;
mod app_menu;
mod app_modules;
mod app_state;
mod bindings;
mod bundle_config;
mod capabilities;
mod changes_commands;
mod command_failure_logs;
mod deferred_environment;
mod folder_trust;
mod language_commands;
mod language_shutdown;
mod launcher_traces;
mod login_environment;
mod navigation_guards;
mod open_web_page;
mod open_work_roots;
mod output_flow;
mod persistence_commands;
mod ping;
mod preview_host;
mod provider_commands;
mod pull_requests;
mod relaunch;
mod session_commands;
mod shutdown;
mod stage_tack_hook;
mod storage_status;
mod subagent_requests;
mod terminal_commands;
mod updater;
mod webview_authority;
mod webview_reload;
mod window_identity;
mod window_theme;
