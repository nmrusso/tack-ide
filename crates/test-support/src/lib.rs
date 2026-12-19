//! Dev-only helpers shared by the crates' tests (`[dev-dependencies]` only, never a normal
//! dependency): the fake program tests start instead of real CLIs (`fake_program`, built from
//! `fakes/` for every platform), scratch directories, waiting without fixed sleeps, git isolated
//! from the user's config, absolute paths of this system from their Unix spelling (`abs`),
//! migrated temporary databases, event subscriptions, clocks, trusted folders, process liveness,
//! inotify watches (Linux), captured logs, Unix file semantics that compile everywhere (`unix`)
//! and the app's hook transport (`HookStream`, `FakeHookApp`: a Unix socket, a named pipe on
//! Windows).
//!
//! Not a layered module: `crates/arch-tests` classifies it as test support and does not scan it.
//! Helpers fail loudly (panic) on broken setup, as test code does.

#![expect(
    clippy::expect_used,
    reason = "test helpers fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers fail loudly on a failing setup command"
)]

mod clock;
mod database;
mod events;
mod fake_program;
mod git;
mod hook_transport;
mod inotify;
mod logs;
mod paths;
mod process;
mod scratch;
mod terminal_text;
mod trust;
pub mod unix;
mod waiting;

pub use clock::fixed_clock;
pub use database::{close_database, database_file, open_migrated_database, reopen_newer_than_app};
pub use events::{drain, next_event, wait_for_event};
pub use fake_program::{
    fake_program, fake_program_playing, program_file_name, search_path_with, system_search_path,
};
pub use git::{git, isolated_git};
pub use hook_transport::{FakeHookApp, HookStream, hook_socket_dir, hook_socket_in};
pub use inotify::{inotify_watches_in, inotify_watches_on};
pub use logs::logged;
pub use paths::{abs, abs_path};
pub use process::{kill_process, process_exists, process_is_gone};
pub use scratch::{ScratchDir, scratch_dir, scratch_dir_in};
pub use terminal_text::without_escape_sequences;
pub use trust::{FakeTrustedRoots, trusting_everything};
pub use waiting::{TIMEOUT, eventually, eventually_progressing, eventually_some};
