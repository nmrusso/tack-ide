pub(crate) mod cli_git;
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod fake_git;
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod fake_git_state_watcher;
pub(crate) mod git_cli;
pub(crate) mod git_reads;
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod locate_hold;
pub(crate) mod no_trusted_roots;
pub(crate) mod notify_git_state_watcher;
pub(crate) mod working_tree_files;
