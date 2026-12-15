use providers::ProviderKind;
use uuid::Uuid;

/// The id of the CLI's own session (Claude's `--session-id`). The app chooses it for providers
/// that accept one at launch, so it never has to be discovered.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProviderSessionId(String);

impl ProviderSessionId {
    /// A fresh id for a new CLI session of `provider`; `None` when the provider picks its own
    /// (Codex: discovered later, from its rollout file).
    pub fn for_new_session(provider: ProviderKind) -> Option<Self> {
        provider
            .accepts_session_id_at_launch()
            .then(|| Self(Uuid::new_v4().to_string()))
    }

    /// An id the CLI's session already has (saved by a previous run).
    pub(crate) fn existing(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The id its CLI reported for the conversation it runs now (Claude after `/clear` or
    /// `/resume`).
    pub(crate) fn reported(id: &str) -> Self {
        Self(id.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_gets_a_new_uuid_each_time() {
        let first = ProviderSessionId::for_new_session(ProviderKind::Claude).expect("claude");
        let second = ProviderSessionId::for_new_session(ProviderKind::Claude).expect("claude");
        assert!(Uuid::parse_str(first.as_str()).is_ok());
        assert_ne!(first, second);
    }

    #[test]
    fn codex_gets_none() {
        assert_eq!(
            ProviderSessionId::for_new_session(ProviderKind::Codex),
            None
        );
    }
}
