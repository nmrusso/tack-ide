use serde::{Deserialize, Serialize};

/// The agent CLI the code assistant runs on (the Provider module's `claude` / `codex`; Claude by
/// default).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssistantProvider {
    #[default]
    Claude,
    Codex,
}

impl AssistantProvider {
    /// The Provider module's name of the CLI (`claude`, `codex`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
        }
    }
}
