use crate::application::commands::save_run_configuration_command::SaveRunConfigurationCommand;
use crate::application::mappers::run_configuration_view::RunConfigurationView;
use crate::application::services::run_configurations::RunConfigurations;
use crate::application::validations::ids::project_id;
use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::types::detected_kind::DetectedKind;
use crate::domain::types::run_configuration_draft::RunConfigurationDraft;
use crate::domain::types::run_error::RunError;
use crate::domain::types::run_origin::RunOrigin;

/// Saves a run configuration: a new one of the user, or a change of a detected or saved one
/// (same key). Blocking (database).
#[derive(Clone)]
pub struct SaveRunConfigurationHandler {
    configurations: RunConfigurations,
}

impl SaveRunConfigurationHandler {
    pub(crate) fn new(configurations: RunConfigurations) -> Self {
        Self { configurations }
    }

    pub fn handle(
        &self,
        command: SaveRunConfigurationCommand,
    ) -> Result<RunConfigurationView, RunError> {
        let project_id = project_id(&command.project_id)?;
        let key = match &command.key {
            None => RunConfigurationKey::new_user_defined(),
            Some(key) => RunConfigurationKey::parse(key)?,
        };
        let origin = if key.is_user_defined() {
            RunOrigin::UserDefined
        } else {
            let kind = key
                .as_str()
                .split_once(':')
                .and_then(|(kind, _)| DetectedKind::parse(kind))
                .ok_or_else(|| RunError::InvalidId(key.to_string()))?;
            RunOrigin::Detected(kind)
        };
        let configuration = RunConfiguration::new(
            project_id,
            key,
            origin,
            RunConfigurationDraft {
                name: command.name,
                command: command.command,
                cwd: command.cwd,
                env: command
                    .env
                    .into_iter()
                    .map(|var| (var.name, var.value))
                    .collect(),
                port: command.port.map(|port| (port.var, port.default_port)),
                url_pattern: command.url_pattern,
            },
        )?;
        self.configurations.save(&configuration)?;
        tracing::info!(key = %configuration.key(), %project_id, "run configuration saved");
        Ok(RunConfigurationView::of(&configuration, true))
    }
}
