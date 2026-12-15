use std::path::Path;

use providers::wiring::ProviderHandlers;
use providers::{LocateProviderSessionQuery, ProviderKind};
use shared::Timestamp;

use crate::application::ports::provider_session_discovery::ProviderSessionDiscovery;

/// `ProviderSessionDiscovery` on the Provider module, through its contract: the
/// `LocateProviderSession` query (Codex rollout files).
pub(crate) struct ModuleProviderSessionDiscovery {
    providers: ProviderHandlers,
}

impl ModuleProviderSessionDiscovery {
    pub(crate) fn new(providers: ProviderHandlers) -> Self {
        Self { providers }
    }
}

impl ProviderSessionDiscovery for ModuleProviderSessionDiscovery {
    fn wait_for(
        &self,
        provider: ProviderKind,
        cwd: &Path,
        started_after: Timestamp,
        exclude: &[String],
    ) -> Option<String> {
        self.providers
            .locate_provider_session
            .handle(LocateProviderSessionQuery {
                kind: provider,
                cwd: cwd.to_owned(),
                started_after,
                exclude: exclude.to_vec(),
            })
    }
}
