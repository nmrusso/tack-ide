//! Process kernel: the child processes the app starts for the user.
//!
//! Like `storage`, an infrastructure kernel rather than a layered module: only `infrastructure`
//! (and `wiring.rs`) may use it, and no domain may (`process-only-in-infrastructure`,
//! `domain-is-pure`).
//!
//! - [`resolve_on_path`]: a program name looked up on the `PATH` of a
//!   [`ProcessEnvironment`](shared::ProcessEnvironment) (the user's login shell's; on Windows,
//!   with the extensions of `PATHEXT` the app can start: [`windows_program_extensions`]).
//! - [`leave_app_image_out`] / [`without_app_image`]: the environment of what the app starts
//!   without what an AppImage's launcher added for the app itself.
//! - [`open_with_desktop`]: a link or a folder in the desktop's program for it (Linux).
//! - [`BoundedCommand`]: a short command run to its end within a deadline, in its own process
//!   group, its output drained on threads; past the deadline the whole group is killed. In a
//!   session of its own when it must not touch the terminal the app was started from (through
//!   `setsid` on Linux, `perl` on macOS).
//! - [`user_shell`]: the user's login shell, `$SHELL` or their account's ([`account_shell`]); on
//!   Windows PowerShell 7, else Windows PowerShell, else `cmd.exe`.
//! - [`usual_bin_folders`]: where CLIs are usually installed for one user, for when the `PATH`
//!   their login shell sets up is not known.
//! - [`ProcessGroupChild`]: a long-lived child leading its own process group, ended with
//!   everything it started and never reaped before its group is signalled. On Windows, a job
//!   object stands for the group (`ProcessJob`) and no child gets a console window.
//! - [`process_table`]: what the system's process table says about any process (the members of
//!   a process session, whether one still runs, its folder): `/proc` on Linux, `libproc` on
//!   macOS, Toolhelp and the process's own block on Windows (`sysinfo`).
//! - [`GIT_CONFIG_PINS`]: the git config fixed on the git the app runs for itself, directly or
//!   through another CLI ([`git_config_pin_variables`]).
//! - [`restricted_git_variables`]: what keeps that git from running what a repository names (its
//!   filter drivers, hooks and transports), for folders the user does not trust.
//! - [`start_path`]: a path a program is started with, without the `\\?\` of a canonical Windows
//!   path when the plain form names the same file (`cmd.exe` cannot use it as its folder).
//! - [`raise_open_files_limit`]: the app's own limit of open files, raised on macOS (an app
//!   opened from Finder gets 256), which its file watchers and the sessions' tools need.

mod app_image;
mod bounded_command;
mod bounded_command_error;
mod bounded_output;
#[cfg(not(any(target_os = "macos", windows)))]
mod desktop_opener;
mod git_config_pins;
mod git_restrictions;
mod open_files_limit;
mod os_bytes;
mod output_drain;
#[cfg(unix)]
mod process_group_child;
// No process groups on Windows: the child in a job object, behind the same contract.
#[cfg(windows)]
#[path = "process_group_child_windows.rs"]
mod process_group_child;
#[cfg(windows)]
mod process_job;
pub mod process_table;
mod resolve_error;
mod resolve_on_path;
mod start_path;
mod submodule_ignores;
mod user_shell;
mod usual_bin_folders;

pub use app_image::{leave_app_image_out, without_app_image, without_mounted_app_images};
pub use bounded_command::BoundedCommand;
pub use bounded_command_error::BoundedCommandError;
pub use bounded_output::BoundedOutput;
#[cfg(not(any(target_os = "macos", windows)))]
pub use desktop_opener::open_with_desktop;
pub use git_config_pins::{GIT_CONFIG_PINS, git_config_pin_variables};
pub use git_restrictions::{
    GIT_CONFIG_LISTING, GitConfigListingError, repository_commands_undone,
    restricted_git_variables, undoing_repository_commands,
};
pub use open_files_limit::raise_open_files_limit;
pub use process_group_child::ProcessGroupChild;
#[cfg(windows)]
pub use process_job::ProcessJob;
pub use resolve_error::ResolveError;
pub use resolve_on_path::{resolve_on_path, windows_program_extensions};
pub use start_path::start_path;
pub use user_shell::{account_shell, user_shell};
pub use usual_bin_folders::usual_bin_folders;
