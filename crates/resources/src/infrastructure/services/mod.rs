#[cfg(target_os = "macos")]
pub(crate) mod libproc_process_stats;
pub(crate) mod module_resource_owners;
// macOS and Windows have no `/proc`: there the adapter reads only the tests' fixture.
#[cfg(any(not(any(target_os = "macos", windows)), test, feature = "test-support"))]
pub(crate) mod proc_fs_process_stats;
#[cfg(windows)]
pub(crate) mod sysinfo_process_stats;
