use std::time::Duration;

use providers::ProviderKind;

/// Settings → Assistant as a request uses them: the default CLI, each CLI's model (`None`: its
/// own default), whether the worktree's instructions and skills are loaded, and the timeout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistantDefaults {
    pub provider: ProviderKind,
    pub claude_model: Option<String>,
    pub codex_model: Option<String>,
    pub load_project_context: bool,
    pub timeout: Duration,
}

impl AssistantDefaults {
    pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);

    /// The model configured for `provider`.
    pub fn model_for(&self, provider: ProviderKind) -> Option<&str> {
        match provider {
            ProviderKind::Claude => self.claude_model.as_deref(),
            ProviderKind::Codex => self.codex_model.as_deref(),
        }
    }
}

impl Default for AssistantDefaults {
    fn default() -> Self {
        Self {
            provider: ProviderKind::Claude,
            claude_model: None,
            codex_model: None,
            load_project_context: true,
            timeout: Self::DEFAULT_TIMEOUT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_provider_has_its_own_model() {
        let defaults = AssistantDefaults {
            claude_model: Some("haiku".to_owned()),
            ..AssistantDefaults::default()
        };
        assert_eq!(defaults.model_for(ProviderKind::Claude), Some("haiku"));
        assert_eq!(defaults.model_for(ProviderKind::Codex), None);
    }
}
