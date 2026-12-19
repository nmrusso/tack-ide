use std::sync::Arc;

use crate::application::queries::plan_launch_query::PlanLaunchQuery;
use crate::domain::model::activity_hook::ActivityHook;
use crate::domain::model::launch_options::LaunchOptions;
use crate::domain::services::binary_locator::BinaryLocator;
use crate::domain::services::hook_settings_file::HookSettingsFile;
use crate::domain::services::launch_plan;
use crate::domain::types::planned_launch::PlannedLaunch;
use crate::domain::types::provider_error::ProviderError;
use crate::domain::types::provider_kind::ProviderKind;

/// Plans how to start a session (new or resumed): finds the provider's binary on `PATH` and
/// builds its command line with `launch_plan`.
///
/// Cheap (a `PATH` lookup, no process started): it does not re-run `--version`. With an
/// `ActivityHook`, the sessions it plans report their activity to the app; when the hook hands
/// Claude's settings over in a file, a Claude launch writes it first (`HookSettingsFile`).
#[derive(Clone)]
pub struct PlanLaunchHandler {
    locator: Arc<dyn BinaryLocator>,
    hook: Option<ActivityHook>,
    hook_settings: Arc<dyn HookSettingsFile>,
}

impl PlanLaunchHandler {
    /// Binaries found by `locator`; with a `hook`, the launches it plans report through it, its
    /// settings file written through `hook_settings`.
    pub(crate) fn new(
        locator: Arc<dyn BinaryLocator>,
        hook: Option<ActivityHook>,
        hook_settings: Arc<dyn HookSettingsFile>,
    ) -> Self {
        Self {
            locator,
            hook,
            hook_settings,
        }
    }

    pub fn handle(&self, query: PlanLaunchQuery) -> Result<PlannedLaunch, ProviderError> {
        let binary = self
            .locator
            .locate(query.kind.binary_name())
            .ok_or(ProviderError::NotInstalled(query.kind))?;
        if query.kind == ProviderKind::Claude
            && let Some(hook) = &self.hook
            && let Some(file) = hook.settings_file()
        {
            self.hook_settings
                .write(file, &launch_plan::claude_hook_settings(hook))?;
        }
        let planned = launch_plan::plan(
            query.mode,
            query.kind,
            binary,
            query.cwd,
            query.provider_session_id.as_deref(),
            query.name.as_deref(),
            self.hook.as_ref(),
        )?;
        let options = query
            .options
            .unwrap_or_else(|| LaunchOptions::default_for(query.kind));
        launch_plan::with_options(planned, query.mode, query.kind, &options)
    }
}
