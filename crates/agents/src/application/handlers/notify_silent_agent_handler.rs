use std::sync::Arc;

use shared::Clock;

use crate::application::commands::notify_silent_agent_command::NotifySilentAgentCommand;
use crate::application::ports::silence_notifier::SilenceNotifier;
use crate::application::services::agent_notification_settings::AgentNotificationSettings;
use crate::application::services::agent_runs::AgentRuns;
use crate::domain::types::silence_notice::SilenceNotice;

/// Shows an OS notification for a silent subagent: titled with what it was doing, with the
/// UI's text. Nothing is shown before the UI set its texts, or for a run that is not silent
/// now (it ended, or its session did, after the silence was detected).
#[derive(Clone)]
pub struct NotifySilentAgentHandler {
    settings: AgentNotificationSettings,
    notifier: Arc<dyn SilenceNotifier>,
    clock: Arc<dyn Clock>,
    runs: AgentRuns,
}

impl NotifySilentAgentHandler {
    pub(crate) fn new(
        settings: AgentNotificationSettings,
        notifier: Arc<dyn SilenceNotifier>,
        clock: Arc<dyn Clock>,
        runs: AgentRuns,
    ) -> Self {
        Self {
            settings,
            notifier,
            clock,
            runs,
        }
    }

    pub fn handle(&self, command: NotifySilentAgentCommand) {
        // The run as it is now: the event may be stale.
        let Ok(run) = self.runs.find(command.run.session_id(), command.run.id()) else {
            return;
        };
        let Some(silent_for) = run.silent_for(self.clock.now()) else {
            return;
        };
        let Some(texts) = self.settings.texts() else {
            tracing::debug!(agent_id = %run.id(), "silent subagent not notified: no texts yet");
            return;
        };
        self.notifier.notify(SilenceNotice {
            session_id: run.session_id().to_string(),
            agent_id: run.id().to_string(),
            title: run.label().to_owned(),
            body: texts.silent_body(silent_for.as_secs() / 60),
        });
    }
}
