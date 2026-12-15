use std::sync::Arc;

use sessions::wiring::SessionHandlers;
use sessions::{
    AskingSubagent, AttentionNotifier, AttentionReason, NotifySessionAttentionCommand, WaitReason,
};
use shared::SessionId;

use crate::application::ports::subagent_attention::SubagentAttention;
use crate::domain::types::request_kind::RequestKind;

/// `SubagentAttention` on the Session module's contract: `NotifySessionAttention` through the
/// app's one notifier, so a subagent's request follows the rules of its session's own (nothing
/// while the user looks at it, the UI's texts, a click activates the session).
pub(crate) struct ModuleSubagentAttention {
    sessions: SessionHandlers,
    notifier: Arc<dyn AttentionNotifier>,
}

impl ModuleSubagentAttention {
    pub(crate) fn new(sessions: SessionHandlers, notifier: Arc<dyn AttentionNotifier>) -> Self {
        Self { sessions, notifier }
    }
}

impl SubagentAttention for ModuleSubagentAttention {
    fn ask(&self, session_id: SessionId, label: Option<&str>, kind: RequestKind) {
        let reason = match kind {
            RequestKind::Permission => WaitReason::Permission,
            RequestKind::Question => WaitReason::Question,
            RequestKind::Plan => WaitReason::PlanApproval,
            RequestKind::OpenSession => WaitReason::Unknown,
        };
        let notified = self
            .sessions
            .notify_session_attention(self.notifier.clone())
            .handle(NotifySessionAttentionCommand {
                session_id,
                reason: AttentionReason::Waiting(reason),
                subagent: Some(AskingSubagent {
                    label: label.map(str::to_owned),
                }),
            });
        if let Err(error) = notified {
            tracing::debug!(error = %shared::error_chain(&error), "no notification for a subagent's request");
        }
    }
}
