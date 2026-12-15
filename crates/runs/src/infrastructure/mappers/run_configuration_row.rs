use projects::ProjectId;
use sqlx::Row;
use sqlx::sqlite::SqliteRow;

use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::types::detected_kind::DetectedKind;
use crate::domain::types::run_configuration_draft::RunConfigurationDraft;
use crate::domain::types::run_origin::RunOrigin;
use crate::infrastructure::mappers::run_configuration_row_error::RunConfigurationRowError;

/// A `run_configurations` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RunConfigurationRow {
    pub(crate) project_id: String,
    pub(crate) key: String,
    pub(crate) name: String,
    pub(crate) command: String,
    pub(crate) cwd: String,
    pub(crate) env_json: String,
    pub(crate) port_var: Option<String>,
    pub(crate) default_port: Option<i64>,
    pub(crate) url_pattern: Option<String>,
    pub(crate) origin: String,
}

const USER_DEFINED: &str = "user";

impl RunConfigurationRow {
    pub(crate) fn read(row: &SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            project_id: row.try_get("project_id")?,
            key: row.try_get("key")?,
            name: row.try_get("name")?,
            command: row.try_get("command")?,
            cwd: row.try_get("cwd")?,
            env_json: row.try_get("env_json")?,
            port_var: row.try_get("port_var")?,
            default_port: row.try_get("default_port")?,
            url_pattern: row.try_get("url_pattern")?,
            origin: row.try_get("origin")?,
        })
    }

    pub(crate) fn of(configuration: &RunConfiguration) -> Self {
        let env: Vec<(&str, &str)> = configuration
            .env()
            .iter()
            .map(|var| (var.name(), var.value()))
            .collect();
        Self {
            project_id: configuration.project_id().to_string(),
            key: configuration.key().to_string(),
            name: configuration.name().to_owned(),
            command: configuration.command().to_owned(),
            cwd: configuration.cwd().as_str().to_owned(),
            env_json: serde_json::to_string(&env).unwrap_or_else(|_| "[]".to_owned()),
            port_var: configuration.port().map(|port| port.var().to_owned()),
            default_port: configuration
                .port()
                .map(|port| i64::from(port.default_port())),
            url_pattern: configuration
                .url_pattern()
                .map(|pattern| pattern.as_str().to_owned()),
            origin: match configuration.origin() {
                RunOrigin::UserDefined => USER_DEFINED.to_owned(),
                RunOrigin::Detected(kind) => kind.as_str().to_owned(),
            },
        }
    }

    /// The configuration, every rule checked again; why not when the row breaks one (a newer
    /// app wrote it).
    pub(crate) fn into_configuration(self) -> Result<RunConfiguration, RunConfigurationRowError> {
        let project_id =
            ProjectId::parse(&self.project_id).map_err(RunConfigurationRowError::ProjectId)?;
        let key = RunConfigurationKey::parse(&self.key).map_err(RunConfigurationRowError::Key)?;
        let origin = if self.origin == USER_DEFINED {
            RunOrigin::UserDefined
        } else {
            RunOrigin::Detected(
                DetectedKind::parse(&self.origin)
                    .ok_or_else(|| RunConfigurationRowError::UnknownOrigin(self.origin.clone()))?,
            )
        };
        let env: Vec<(String, String)> =
            serde_json::from_str(&self.env_json).map_err(RunConfigurationRowError::Env)?;
        let port = match (self.port_var, self.default_port) {
            (Some(var), Some(port)) => Some((
                var,
                u16::try_from(port).map_err(|_| RunConfigurationRowError::PortOutOfRange(port))?,
            )),
            _ => None,
        };
        RunConfiguration::new(
            project_id,
            key,
            origin,
            RunConfigurationDraft {
                name: self.name,
                command: self.command,
                cwd: self.cwd,
                env,
                port,
                url_pattern: self.url_pattern,
            },
        )
        .map_err(RunConfigurationRowError::Rule)
    }
}
