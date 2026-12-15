pub(crate) mod module_session_providers;
pub(crate) mod module_subagent_attention;
pub(crate) mod module_subagent_directory;
pub(crate) mod module_subagent_waits;
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod no_session_providers;
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod no_subagent_directory;
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod no_subagent_waits;
