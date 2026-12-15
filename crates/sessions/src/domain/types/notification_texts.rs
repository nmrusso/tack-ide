use crate::domain::types::attention_reason::AttentionReason;
use crate::domain::types::wait_reason::WaitReason;

/// The bodies of the OS notifications, in the user's language. They come from the UI's
/// translations (never written in Rust); until the UI sets them, no notification is sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationTexts {
    pub permission: String,
    pub question: String,
    pub plan_approval: String,
    pub waiting: String,
    pub finished: String,
}

impl NotificationTexts {
    /// The body for `reason`.
    pub fn body(&self, reason: AttentionReason) -> &str {
        match reason {
            AttentionReason::Waiting(WaitReason::Permission) | AttentionReason::Prompted => {
                &self.permission
            }
            AttentionReason::Waiting(WaitReason::Question) => &self.question,
            AttentionReason::Waiting(WaitReason::PlanApproval) => &self.plan_approval,
            AttentionReason::Waiting(WaitReason::Unknown) => &self.waiting,
            AttentionReason::Finished => &self.finished,
        }
    }
}
