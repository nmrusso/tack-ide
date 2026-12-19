pub(crate) mod bus_activity_source;
pub(crate) mod codex_model_cache;
pub(crate) mod codex_rollout_locator;
pub(crate) mod hook_frame_reader;
// The hook transport is a Unix socket: Windows has none of it yet (`HookListener` cannot start).
#[cfg(unix)]
pub(crate) mod hook_reply_registry;
#[cfg(unix)]
pub(crate) mod hook_socket_listener;
pub(crate) mod hook_socket_path;
pub(crate) mod no_hook_decisions;
pub(crate) mod path_binary_locator;
#[cfg(unix)]
pub(crate) mod socket_hook_decisions;
