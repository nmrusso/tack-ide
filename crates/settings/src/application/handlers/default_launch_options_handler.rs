use providers::{LaunchOptions, LaunchOptionsView, ProviderKind};

use crate::application::queries::default_launch_options_query::DefaultLaunchOptionsQuery;
use crate::application::services::launch_options_memory::LaunchOptionsMemory;
use crate::domain::types::settings_error::SettingsError;

/// The options a new session starts from: the project's last ones for that provider, else the
/// provider's defaults (also when what was remembered is no longer valid).
#[derive(Clone)]
pub struct DefaultLaunchOptionsHandler {
    memory: LaunchOptionsMemory,
}

impl DefaultLaunchOptionsHandler {
    pub(crate) fn new(memory: LaunchOptionsMemory) -> Self {
        Self { memory }
    }

    pub fn handle(
        &self,
        query: DefaultLaunchOptionsQuery,
    ) -> Result<LaunchOptionsView, SettingsError> {
        let provider = ProviderKind::from(query.provider);
        let remembered = self
            .memory
            .read()?
            .get(&query.project_id, provider.as_str())
            .cloned()
            .and_then(|value| serde_json::from_value::<LaunchOptionsView>(value).ok())
            .and_then(|view| LaunchOptions::try_from(view).ok())
            .filter(|options| options.provider() == provider);
        let options = remembered.unwrap_or_else(|| LaunchOptions::default_for(provider));
        Ok(LaunchOptionsView::from(&options))
    }
}
