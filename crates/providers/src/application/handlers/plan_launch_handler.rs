use std::sync::Arc;

use crate::application::queries::plan_launch_query::PlanLaunchQuery;
use crate::domain::model::activity_hook::ActivityHook;
use crate::domain::model::launch_options::LaunchOptions;
use crate::domain::services::binary_locator::BinaryLocator;
use crate::domain::services::launch_plan;
use crate::domain::types::planned_launch::PlannedLaunch;
use crate::domain::types::provider_error::ProviderError;

/// Plans how to start a session (new or resumed): finds the provider's binary on `PATH` and
/// builds its command line with `launch_plan`.
///
/// Cheap (a `PATH` lookup, no process started): it does not re-run `--version`. With an
/// `ActivityHook`, the sessions it plans report their activity to the app.
#[derive(Clone)]
pub struct PlanLaunchHandler {
    locator: Arc<dyn BinaryLocator>,
    hook: Option<ActivityHook>,
}

impl PlanLaunchHandler {
    /// Binaries found by `locator`; with a `hook`, the launches it plans report through it.
    pub(crate) fn new(locator: Arc<dyn BinaryLocator>, hook: Option<ActivityHook>) -> Self {
        Self { locator, hook }
    }

    pub fn handle(&self, query: PlanLaunchQuery) -> Result<PlannedLaunch, ProviderError> {
        let binary = self
            .locator
            .locate(query.kind.binary_name())
            .ok_or(ProviderError::NotInstalled(query.kind))?;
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
