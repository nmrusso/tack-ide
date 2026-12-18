#[cfg(target_os = "macos")]
pub(crate) mod libproc_process_stats;
pub(crate) mod module_resource_owners;
// macOS has no `/proc`: there the adapter reads only the tests' fixture.
#[cfg(any(not(target_os = "macos"), test, feature = "test-support"))]
pub(crate) mod proc_fs_process_stats;
