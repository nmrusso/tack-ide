use std::sync::Arc;

use sessions::{AttentionNotice, AttentionNotifier};

use crate::application::ports::silence_notifier::SilenceNotifier;
use crate::domain::types::silence_notice::SilenceNotice;

/// `SilenceNotifier` over the Session module's contract (its `AttentionNotifier`): the app has
/// one OS notifier, and a click on a silent subagent's notification activates its session.
pub(crate) struct ModuleSilenceNotifier {
    notifier: Arc<dyn AttentionNotifier>,
}

impl ModuleSilenceNotifier {
    pub(crate) fn new(notifier: Arc<dyn AttentionNotifier>) -> Self {
        Self { notifier }
    }
}

impl SilenceNotifier for ModuleSilenceNotifier {
    fn notify(&self, notice: SilenceNotice) {
        tracing::debug!(agent_id = %notice.agent_id, "silent subagent notified");
        self.notifier.notify(AttentionNotice {
            session_id: notice.session_id,
            title: notice.title,
            body: notice.body,
        });
    }
}
