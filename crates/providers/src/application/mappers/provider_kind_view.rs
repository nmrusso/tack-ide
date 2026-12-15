use serde::{Deserialize, Serialize};

use crate::domain::types::provider_kind::ProviderKind;

/// `ProviderKind` for the UI: `"claude"` or `"codex"`. Also what the UI sends when it picks a
/// provider (e.g. in another module's command).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ProviderKindView {
    Claude,
    Codex,
}

impl From<ProviderKind> for ProviderKindView {
    fn from(kind: ProviderKind) -> Self {
        match kind {
            ProviderKind::Claude => Self::Claude,
            ProviderKind::Codex => Self::Codex,
        }
    }
}

impl From<ProviderKindView> for ProviderKind {
    fn from(kind: ProviderKindView) -> Self {
        match kind {
            ProviderKindView::Claude => Self::Claude,
            ProviderKindView::Codex => Self::Codex,
        }
    }
}
