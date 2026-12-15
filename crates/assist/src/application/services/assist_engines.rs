use std::sync::Arc;

use providers::ProviderKind;

use crate::application::ports::assist_engine::AssistEngine;

/// The engine of each provider.
#[derive(Clone)]
pub(crate) struct AssistEngines {
    claude: Arc<dyn AssistEngine>,
    codex: Arc<dyn AssistEngine>,
}

impl AssistEngines {
    pub(crate) fn new(claude: Arc<dyn AssistEngine>, codex: Arc<dyn AssistEngine>) -> Self {
        Self { claude, codex }
    }

    pub(crate) fn of(&self, provider: ProviderKind) -> &dyn AssistEngine {
        match provider {
            ProviderKind::Claude => self.claude.as_ref(),
            ProviderKind::Codex => self.codex.as_ref(),
        }
    }
}
