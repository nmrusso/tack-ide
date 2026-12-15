use serde::Serialize;

use crate::application::mappers::run_env_var_view::RunEnvVarView;
use crate::application::mappers::run_origin_view::RunOriginView;
use crate::application::mappers::run_port_view::RunPortView;
use crate::domain::model::run_configuration::RunConfiguration;

/// A run configuration, for the UI (Project settings → Run, the Run menu).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RunConfigurationView {
    /// What identifies it in its project (start it with this key).
    pub key: String,
    pub project_id: String,
    pub name: String,
    pub command: String,
    /// Relative to the worktree (`""`: its root).
    pub cwd: String,
    pub env: Vec<RunEnvVarView>,
    pub port: Option<RunPortView>,
    pub url_pattern: Option<String>,
    pub origin: RunOriginView,
    /// Saved in the app: the user's own, or the user's change of a detected one (deleting it
    /// brings the detected one back).
    pub saved: bool,
}

impl RunConfigurationView {
    pub(crate) fn of(configuration: &RunConfiguration, saved: bool) -> Self {
        Self {
            key: configuration.key().to_string(),
            project_id: configuration.project_id().to_string(),
            name: configuration.name().to_owned(),
            command: configuration.command().to_owned(),
            cwd: configuration.cwd().as_str().to_owned(),
            env: configuration
                .env()
                .iter()
                .map(|var| RunEnvVarView {
                    name: var.name().to_owned(),
                    value: var.value().to_owned(),
                })
                .collect(),
            port: configuration.port().map(|port| RunPortView {
                var: port.var().to_owned(),
                default_port: port.default_port(),
            }),
            url_pattern: configuration
                .url_pattern()
                .map(|pattern| pattern.as_str().to_owned()),
            origin: configuration.origin().into(),
            saved,
        }
    }
}
