// Only Windows starts batch files through `cmd.exe`; the rules are tested everywhere.
#[cfg(windows)]
pub(crate) mod batch_file_arguments;
pub(crate) mod module_shell_preference;
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod no_shell_preference;
pub(crate) mod portable_pty_host;
pub(crate) mod process_session;
pub(crate) mod pty_error;
