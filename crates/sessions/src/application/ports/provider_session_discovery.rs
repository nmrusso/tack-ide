use std::path::Path;

use providers::ProviderKind;
use shared::Timestamp;

/// Port: finds the id a provider's CLI gave a session it chose itself (Codex).
pub trait ProviderSessionDiscovery: Send + Sync {
    /// Waits (blocking, up to the adapter's own limit) for the CLI session of `provider`
    /// started in `cwd` at or after `started_after` and not in `exclude`; `None` when none
    /// appeared in time.
    fn wait_for(
        &self,
        provider: ProviderKind,
        cwd: &Path,
        started_after: Timestamp,
        exclude: &[String],
    ) -> Option<String>;
}
