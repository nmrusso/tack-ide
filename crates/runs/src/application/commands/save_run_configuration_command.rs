use serde::Deserialize;

use crate::application::mappers::run_env_var_view::RunEnvVarView;
use crate::application::mappers::run_port_view::RunPortView;

/// Save a run configuration of project `projectId`: a new one of the user (`key` `null`), a
/// change of a detected one (its key), or a change of a saved one (its key).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SaveRunConfigurationCommand {
    pub project_id: String,
    pub key: Option<String>,
    pub name: String,
    /// A shell command line; `$PORT` (the port variable) is set when the run starts.
    pub command: String,
    /// Relative to the worktree (`""`: its root).
    pub cwd: String,
    pub env: Vec<RunEnvVarView>,
    pub port: Option<RunPortView>,
    /// A regular expression for the URL in the output (its first group, else the match);
    /// `null`: the first `http://localhost:<port>` URL.
    pub url_pattern: Option<String>,
}
