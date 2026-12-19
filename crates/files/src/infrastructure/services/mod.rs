pub(crate) mod bounded_file;
pub(crate) mod entry_watches;
#[cfg(windows)]
pub(crate) mod explorer_system_revealer;
pub(crate) mod file_ownership;
#[cfg(any(target_os = "macos", test, feature = "test-support"))]
pub(crate) mod finder_system_revealer;
pub(crate) mod folder_handle;
pub(crate) mod folder_rules;
pub(crate) mod folder_watcher;
pub(crate) mod git_exclude;
pub(crate) mod git_global_config;
pub(crate) mod ignore_file;
pub(crate) mod ignore_file_system;
pub(crate) mod ignore_matchers;
pub(crate) mod ignore_rules;
pub(crate) mod multiplexed_entry_watcher;
pub(crate) mod notify_file_watcher;
pub(crate) mod operation_step;
pub(crate) mod save_fault;
pub(crate) mod save_strategy;
pub(crate) mod std_file_operations;
pub(crate) mod step_hook;
#[cfg(not(any(target_os = "macos", windows)))]
pub(crate) mod xdg_system_revealer;
