use std::sync::Arc;

use crate::application::queries::locate_provider_session_query::LocateProviderSessionQuery;
use crate::domain::services::provider_session_locator::ProviderSessionLocator;

/// Finds the id a provider gave a session it started (Codex: from its rollout file); `None`
/// when none appeared in time, or the provider has nothing to discover (Claude).
///
/// Blocking: waits up to the locator's limit (the Codex rollout locator polls its folder).
#[derive(Clone)]
pub struct LocateProviderSessionHandler {
    locator: Arc<dyn ProviderSessionLocator>,
}

impl LocateProviderSessionHandler {
    pub(crate) fn new(locator: Arc<dyn ProviderSessionLocator>) -> Self {
        Self { locator }
    }

    pub fn handle(&self, query: LocateProviderSessionQuery) -> Option<String> {
        self.locator
            .wait_for_session(query.kind, &query.cwd, query.started_after, &query.exclude)
    }
}
