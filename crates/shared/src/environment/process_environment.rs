use std::ffi::OsString;
use std::sync::Arc;

/// Port: the environment the processes started for the user get (their login shell's, which a
/// desktop launch lacks). Read when a process starts, so it can be resolved after startup:
/// an implementation may block for a bounded time while it is still being resolved.
pub trait ProcessEnvironment: Send + Sync {
    /// Its variables, as `(name, value)`.
    fn variables(&self) -> Arc<[(String, String)]>;

    /// Its `PATH` (empty when unset).
    fn path(&self) -> OsString {
        self.variables()
            .iter()
            .rev()
            .find(|(name, _)| name == "PATH")
            .map(|(_, value)| OsString::from(value))
            .unwrap_or_default()
    }
}
