use std::path::Path;

use shared::Timestamp;

use crate::domain::types::provider_kind::ProviderKind;

/// Port: finds the id of a CLI session a provider chose on its own (TECHNICAL.md §3.5 Provider,
/// id discovery). Claude never needs it (the app chooses the id with `--session-id`); Codex
/// writes it in its rollout file under `$CODEX_HOME/sessions/`.
pub trait ProviderSessionLocator: Send + Sync {
    /// Waits (blocking, up to the adapter's own limit) for a session of `kind` that started in
    /// `cwd` at or after `started_after` and is not one of `exclude`; returns the id of the
    /// earliest one, or `None` when none appeared in time (or `kind` has nothing to discover).
    fn wait_for_session(
        &self,
        kind: ProviderKind,
        cwd: &Path,
        started_after: Timestamp,
        exclude: &[String],
    ) -> Option<String>;
}
