use std::path::PathBuf;

use crate::domain::model::launch_options::LaunchOptions;
use crate::domain::types::launch_mode::LaunchMode;
use crate::domain::types::provider_kind::ProviderKind;

/// The command line that starts a session of `kind` in `cwd`: a new one, or (`mode`
/// `Resume`) the CLI session `provider_session_id`.
///
/// - `provider_session_id`: new sessions: required for Claude (a UUID the caller generated),
///   must be `None` for Codex. Resume: required for both (Codex: the id bound from its rollout
///   file).
/// - `conversation_seen`: the caller knows `provider_session_id` has a conversation, so it is
///   resumed without looking for it (only meant for `Resume`).
/// - `name`: passed to Claude with `--name` when not blank; Codex has no name at launch.
/// - `options`: the session's launch options (`None`: the provider's defaults); they must be
///   `kind`'s.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanLaunchQuery {
    pub mode: LaunchMode,
    pub kind: ProviderKind,
    pub cwd: PathBuf,
    pub provider_session_id: Option<String>,
    pub conversation_seen: bool,
    pub name: Option<String>,
    pub options: Option<LaunchOptions>,
}
