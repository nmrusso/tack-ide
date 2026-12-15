use projects::ProjectId;
use providers::{LaunchOptions, ProviderKind};
use settings::wiring::SettingsHandlers;
use settings::{DefaultLaunchOptionsQuery, RememberLaunchOptionsCommand};

use crate::application::ports::launch_options_memory::LaunchOptionsMemory;

/// `LaunchOptionsMemory` on the Settings module's contract: `DefaultLaunchOptions` and
/// `RememberLaunchOptions`.
pub(crate) struct ModuleLaunchOptionsMemory {
    settings: SettingsHandlers,
}

impl ModuleLaunchOptionsMemory {
    pub(crate) fn new(settings: SettingsHandlers) -> Self {
        Self { settings }
    }
}

impl LaunchOptionsMemory for ModuleLaunchOptionsMemory {
    fn last_used(&self, project_id: ProjectId, provider: ProviderKind) -> LaunchOptions {
        self.settings
            .default_launch_options
            .handle(DefaultLaunchOptionsQuery {
                project_id: project_id.to_string(),
                provider: provider.into(),
            })
            .ok()
            .and_then(|view| LaunchOptions::try_from(view).ok())
            .filter(|options| options.provider() == provider)
            .unwrap_or_else(|| LaunchOptions::default_for(provider))
    }

    fn remember(&self, project_id: ProjectId, options: &LaunchOptions) {
        if let Err(error) =
            self.settings
                .remember_launch_options
                .handle(RememberLaunchOptionsCommand {
                    project_id: project_id.to_string(),
                    options: options.clone(),
                })
        {
            tracing::warn!(%error, %project_id, "the launch options cannot be remembered");
        }
    }
}
