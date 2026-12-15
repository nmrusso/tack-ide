//! Process kernel: the child processes the app starts for the user.
//!
//! Like `storage`, an infrastructure kernel rather than a layered module: only `infrastructure`
//! (and `wiring.rs`) may use it, and no domain may (`process-only-in-infrastructure`,
//! `domain-is-pure`).
//!
//! - [`resolve_on_path`]: a program name looked up on the `PATH` of a
//!   [`ProcessEnvironment`](shared::ProcessEnvironment) (the user's login shell's).
//! - [`BoundedCommand`]: a short command run to its end within a deadline, in its own process
//!   group, its output drained on threads; past the deadline the whole group is killed. In a
//!   session of its own when it must not touch the terminal the app was started from.
//! - [`usual_bin_folders`]: where CLIs are usually installed for one user, for when the `PATH`
//!   their login shell sets up is not known.
//! - [`ProcessGroupChild`]: a long-lived child leading its own process group, ended with
//!   everything it started and never reaped before its group is signalled.
//! - [`GIT_CONFIG_PINS`]: the git config fixed on the git the app runs for itself, directly or
//!   through another CLI ([`git_config_pin_variables`]).
//! - [`restricted_git_variables`]: what keeps that git from running what a repository names (its
//!   filter drivers, hooks and transports), for folders the user does not trust.

mod bounded_command;
mod bounded_command_error;
mod bounded_output;
mod git_config_pins;
mod git_restrictions;
mod output_drain;
mod process_group_child;
mod resolve_error;
mod resolve_on_path;
mod submodule_ignores;
mod usual_bin_folders;

pub use bounded_command::BoundedCommand;
pub use bounded_command_error::BoundedCommandError;
pub use bounded_output::BoundedOutput;
pub use git_config_pins::{GIT_CONFIG_PINS, git_config_pin_variables};
pub use git_restrictions::{
    GIT_CONFIG_LISTING, GitConfigListingError, repository_commands_undone,
    restricted_git_variables, undoing_repository_commands,
};
pub use process_group_child::ProcessGroupChild;
pub use resolve_error::ResolveError;
pub use resolve_on_path::resolve_on_path;
pub use usual_bin_folders::usual_bin_folders;
