use serde::Serialize;

use crate::domain::types::wait_reason::WaitReason;

/// `WaitReason` for the UI: `"permission" | "question" | "planApproval" | "unknown"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum WaitReasonView {
    Permission,
    Question,
    PlanApproval,
    Unknown,
}

impl From<WaitReason> for WaitReasonView {
    fn from(reason: WaitReason) -> Self {
        match reason {
            WaitReason::Permission => Self::Permission,
            WaitReason::Question => Self::Question,
            WaitReason::PlanApproval => Self::PlanApproval,
            WaitReason::Unknown => Self::Unknown,
        }
    }
}
