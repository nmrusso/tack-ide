use std::sync::Arc;

use crate::application::queries::plan_launch_query::PlanLaunchQuery;
use crate::domain::model::activity_hook::ActivityHook;
use crate::domain::model::launch_options::LaunchOptions;
use crate::domain::services::binary_locator::BinaryLocator;
use crate::domain::services::claude_conversation_locator::ClaudeConversationLocator;
use crate::domain::services::hook_settings_file::HookSettingsFile;
use crate::domain::services::launch_plan;
use crate::domain::types::launch_mode::LaunchMode;
use crate::domain::types::planned_launch::PlannedLaunch;
use crate::domain::types::provider_error::ProviderError;
use crate::domain::types::provider_kind::ProviderKind;

/// Plans how to start a session (new or resumed): finds the provider's binary on `PATH` and
/// builds its command line with `launch_plan`.
///
/// A Claude session to resume whose conversation does not exist is planned as a new one, with the
/// same id and everything else it was created with: Claude refuses to resume it. One the caller
/// saw a conversation in is always resumed: Claude may keep it where the app does not look, and
/// refuses to start a new session with the id of an existing one.
///
/// Cheap (a `PATH` lookup and, to resume Claude, one in its folders; no process started): it does
/// not re-run `--version`. With an `ActivityHook`, the sessions it plans report their activity to
/// the app; when the hook hands Claude's settings over in a file, a Claude launch writes it first
/// (`HookSettingsFile`).
#[derive(Clone)]
pub struct PlanLaunchHandler {
    locator: Arc<dyn BinaryLocator>,
    conversations: Arc<dyn ClaudeConversationLocator>,
    hook: Option<ActivityHook>,
    hook_settings: Arc<dyn HookSettingsFile>,
}

impl PlanLaunchHandler {
    /// Binaries found by `locator`, Claude's conversations by `conversations`; with a `hook`, the
    /// launches it plans report through it, its settings file written through `hook_settings`.
    pub(crate) fn new(
        locator: Arc<dyn BinaryLocator>,
        conversations: Arc<dyn ClaudeConversationLocator>,
        hook: Option<ActivityHook>,
        hook_settings: Arc<dyn HookSettingsFile>,
    ) -> Self {
        Self {
            locator,
            conversations,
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
        let mode = self.mode_to_plan(&query);
        let planned = launch_plan::plan(
            mode,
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
        launch_plan::with_options(planned, mode, query.kind, &options)
    }

    /// `query`'s mode, unless it resumes a Claude conversation nobody saw and that does not exist.
    fn mode_to_plan(&self, query: &PlanLaunchQuery) -> LaunchMode {
        let (LaunchMode::Resume, ProviderKind::Claude, false, Some(session_id)) = (
            query.mode,
            query.kind,
            query.conversation_seen,
            &query.provider_session_id,
        ) else {
            return query.mode;
        };
        let mode = query
            .mode
            .for_conversation(self.conversations.presence(session_id));
        if mode == LaunchMode::New {
            tracing::info!(provider_session_id = %session_id, "no claude conversation to resume; starting it anew");
        }
        mode
    }
}
