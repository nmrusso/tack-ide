use shared::SharedError;
use thiserror::Error;

use crate::domain::types::run_error::RunError;

/// Why a `run_configurations` row is no configuration this app can read (a newer app wrote it,
/// or it was edited by hand). The repository skips such a row and logs this.
#[derive(Debug, Error)]
pub(crate) enum RunConfigurationRowError {
    #[error("invalid project id")]
    ProjectId(#[source] SharedError),
    #[error("invalid key")]
    Key(#[source] RunError),
    #[error("unknown origin `{0}`")]
    UnknownOrigin(String),
    #[error("invalid environment")]
    Env(#[source] serde_json::Error),
    #[error("port {0} out of range")]
    PortOutOfRange(i64),
    /// The row breaks a rule of a run configuration.
    #[error("breaks a rule")]
    Rule(#[source] RunError),
}
