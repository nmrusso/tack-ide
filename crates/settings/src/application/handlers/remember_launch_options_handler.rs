use providers::LaunchOptionsView;

use crate::application::commands::remember_launch_options_command::RememberLaunchOptionsCommand;
use crate::application::services::launch_options_memory::LaunchOptionsMemory;
use crate::domain::model::remembered_launch_options::RememberedLaunchOptions;
use crate::domain::types::settings_error::SettingsError;

/// Remembers a project's last launch options for their provider.
#[derive(Clone)]
pub struct RememberLaunchOptionsHandler {
    memory: LaunchOptionsMemory,
}

impl RememberLaunchOptionsHandler {
    pub(crate) fn new(memory: LaunchOptionsMemory) -> Self {
        Self { memory }
    }

    pub fn handle(&self, command: RememberLaunchOptionsCommand) -> Result<(), SettingsError> {
        let mut remembered = self.memory.read()?;
        let value =
            serde_json::to_value(LaunchOptionsView::from(&command.options)).map_err(|error| {
                SettingsError::InvalidValue {
                    key: RememberedLaunchOptions::KEY.to_owned(),
                    reason: error.to_string(),
                }
            })?;
        remembered.remember(
            &command.project_id,
            command.options.provider().as_str(),
            value,
        );
        self.memory.write(&remembered)
    }
}
