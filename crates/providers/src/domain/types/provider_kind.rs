use std::fmt;
use std::str::FromStr;

use crate::domain::types::provider_error::ProviderError;

/// The agent CLIs the app runs sessions with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ProviderKind {
    Claude,
    Codex,
}

impl ProviderKind {
    /// Every provider, in the order the UI lists them.
    pub const ALL: [Self; 2] = [Self::Claude, Self::Codex];

    /// The executable looked up on `PATH`.
    pub fn binary_name(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
        }
    }

    /// Stable text form (`claude`, `codex`), the inverse of `FromStr`.
    pub fn as_str(self) -> &'static str {
        self.binary_name()
    }

    /// Whether the CLI accepts a session id chosen by the app at launch (`--session-id`).
    pub fn accepts_session_id_at_launch(self) -> bool {
        matches!(self, Self::Claude)
    }
}

impl fmt::Display for ProviderKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for ProviderKind {
    type Err = ProviderError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == text)
            .ok_or_else(|| ProviderError::UnknownProvider(text.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_up_each_cli_by_its_binary_name() {
        assert_eq!(ProviderKind::Claude.binary_name(), "claude");
        assert_eq!(ProviderKind::Codex.binary_name(), "codex");
    }

    #[test]
    fn round_trips_through_its_text_form() {
        for kind in ProviderKind::ALL {
            assert_eq!(kind.to_string().parse::<ProviderKind>(), Ok(kind));
        }
    }

    #[test]
    fn rejects_an_unknown_name() {
        assert_eq!(
            "gemini".parse::<ProviderKind>(),
            Err(ProviderError::UnknownProvider("gemini".to_owned()))
        );
    }

    #[test]
    fn only_claude_takes_a_session_id_at_launch() {
        assert!(ProviderKind::Claude.accepts_session_id_at_launch());
        assert!(!ProviderKind::Codex.accepts_session_id_at_launch());
    }
}
