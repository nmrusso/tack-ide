use std::path::PathBuf;

use shared::Timestamp;

use crate::domain::types::provider_kind::ProviderKind;

/// The id of the CLI session a provider started on its own in `cwd` at or after
/// `started_after` (Codex), other than the ones in `exclude` (already bound to other app
/// sessions).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocateProviderSessionQuery {
    pub kind: ProviderKind,
    pub cwd: PathBuf,
    pub started_after: Timestamp,
    pub exclude: Vec<String>,
}
