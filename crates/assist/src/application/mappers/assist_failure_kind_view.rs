use serde::Serialize;

use crate::domain::types::assist_failure_kind::AssistFailureKind;

/// Why a request ended without a result: `"cliMissing"` (install the CLI), `"notAuthenticated"`
/// (log in to it), `"rateLimited"` (wait, or switch provider), `"timeout"`, `"cancelled"`,
/// `"badOutput"` (the answer broke the format: retry) or `"failed"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum AssistFailureKindView {
    CliMissing,
    NotAuthenticated,
    RateLimited,
    Timeout,
    Cancelled,
    BadOutput,
    Failed,
}

impl From<AssistFailureKind> for AssistFailureKindView {
    fn from(kind: AssistFailureKind) -> Self {
        match kind {
            AssistFailureKind::CliMissing => Self::CliMissing,
            AssistFailureKind::NotAuthenticated => Self::NotAuthenticated,
            AssistFailureKind::RateLimited => Self::RateLimited,
            AssistFailureKind::Timeout => Self::Timeout,
            AssistFailureKind::Cancelled => Self::Cancelled,
            AssistFailureKind::BadOutput => Self::BadOutput,
            AssistFailureKind::Failed => Self::Failed,
        }
    }
}
